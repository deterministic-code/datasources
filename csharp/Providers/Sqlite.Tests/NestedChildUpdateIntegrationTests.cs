using Datasources;
using static Datasources.Cmp;

namespace Datasources.Sqlite.Tests;

[Collection("DatasourceFactory")]
public class NestedChildUpdateIntegrationTests
{
    public NestedChildUpdateIntegrationTests()
    {
        DatasourceFactory.Reset();
        Environment.SetEnvironmentVariable("PROVIDER", "sqlite");
        Environment.SetEnvironmentVariable("DATASOURCE_URL", "sqlite:///:memory:");
        Environment.SetEnvironmentVariable("INSTALLED_PROVIDERS", "sqlite");
    }

    sealed class Play
    {
        public long Id { get; set; }
        public string? Finished { get; set; }
        public List<PlayUser> Users { get; set; } = [];
        public List<PlayUserEvent> UserEvents { get; set; } = [];
    }

    sealed class PlayUser
    {
        public long Id { get; set; }
        public long PlayId { get; set; }
        public long UserId { get; set; }
        public Dictionary<string, string> Settings { get; set; } = [];
        public List<PlayUserEvent> Events { get; set; } = [];
    }

    sealed class PlayUserSetting
    {
        public long Id { get; set; }
        public string Uuid { get; set; } = "";
        public long PlayId { get; set; }
        public long UserId { get; set; }
        public string Name { get; set; } = "";
        public string Value { get; set; } = "";
    }

    sealed class PlayUserEvent
    {
        public long Id { get; set; }
        public string Uuid { get; set; } = "";
        public string Created { get; set; } = "";
        public long PlayId { get; set; }
        public long UserId { get; set; }
        public string Name { get; set; } = "";
    }

    static readonly ChangeCasingMapper Snake = new(Casing.Pascal, Casing.Snake);

    static readonly Schema SettingSchema = new(new Dictionary<string, SchemaColumn>
    {
        ["Id"] = new("integer", IsId: true),
        ["Uuid"] = new("string"),
        ["PlayId"] = new("integer"),
        ["UserId"] = new("integer"),
        ["Name"] = new("string"),
        ["Value"] = new("string"),
    });

    static readonly Schema EventSchema = new(new Dictionary<string, SchemaColumn>
    {
        ["Id"] = new("integer", IsId: true),
        ["Uuid"] = new("string"),
        ["Created"] = new("string"),
        ["PlayId"] = new("integer"),
        ["UserId"] = new("integer"),
        ["Name"] = new("string"),
    });

    static CRUDRepository<T> Open<T>(IConnection connection, string entity, Schema? schema = null) where T : new() =>
        new(connection, new CRUDRepositoryOptions<T>
        {
            Entity = entity,
            Ids = ["Id"],
            PropertyMappings = Snake,
            Schema = schema,
        });

    [Fact]
    public async Task ParentColumnUpdateKeepsNestedDictionaryAndListIds()
    {
        var ds = Datasource.Default;
        var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await command.Execute(new Native("CREATE TABLE plays (id INTEGER PRIMARY KEY AUTOINCREMENT, finished TEXT)"));
        await command.Execute(new Native("CREATE TABLE play_users (id INTEGER PRIMARY KEY AUTOINCREMENT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL)"));
        await command.Execute(new Native("CREATE TABLE play_user_settings (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL)"));
        await command.Execute(new Native("CREATE TABLE play_user_events (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL, created TEXT NOT NULL, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL)"));
        var plays = Open<Play>(connection, "plays");
        var users = Open<PlayUser>(connection, "play_users");
        var settings = Open<PlayUserSetting>(connection, "play_user_settings", SettingSchema);
        var events = Open<PlayUserEvent>(connection, "play_user_events", EventSchema);
        var play = await plays.Create(new Play { Finished = "open" });
        var settingIds = new List<long>();
        var settingUuids = new List<string>();
        var eventIds = new List<long>();
        var eventUuids = new List<string>();
        foreach (var userId in new long[] { 11, 12 })
        {
            await users.Create(new PlayUser { PlayId = play.Id, UserId = userId });
            foreach (var (name, value) in new[] { ("theme", "dark"), ("lives", "3") })
            {
                var row = await settings.Create(new PlayUserSetting
                {
                    PlayId = play.Id,
                    UserId = userId,
                    Name = name,
                    Value = value,
                    Uuid = $"set-{userId}-{name}",
                });
                settingIds.Add(row.Id);
                settingUuids.Add(row.Uuid);
            }
            var ev = await events.Create(new PlayUserEvent
            {
                PlayId = play.Id,
                UserId = userId,
                Name = "join",
                Uuid = $"evt-{userId}",
                Created = "2020-01-01T00:00:00Z",
            });
            eventIds.Add(ev.Id);
            eventUuids.Add(ev.Uuid);
        }
        users.AddEnriched(
            new("Settings", "PlayId", "PlayId", "Value", EnrichmentPropertyType.Dictionary, DictionaryKey: "Name",
                Keys: [new EnrichmentMatch("PlayId", "PlayId"), new EnrichmentMatch("UserId", "UserId")]),
            settings);
        users.AddEnriched(
            new("Events", "PlayId", "PlayId", Type: EnrichmentPropertyType.List,
                Keys: [new EnrichmentMatch("PlayId", "PlayId"), new EnrichmentMatch("UserId", "UserId")]),
            events);
        plays.AddEnriched(new("Users", "Id", "PlayId", Type: EnrichmentPropertyType.List), users);
        plays.AddEnriched(new("UserEvents", "Id", "PlayId", Type: EnrichmentPropertyType.List), events);
        var loaded = await plays.ReadSingle(new Where("Id", eq, play.Id));
        loaded!.Finished = "2026-01-01T00:00:00Z";
        await plays.Update(loaded);
        var storedSettings = await settings.Read().ToListAsync();
        var storedEvents = await events.Read().ToListAsync();
        Assert.Equal(4, storedSettings.Count);
        Assert.Equal(2, storedEvents.Count);
        Assert.Equal(settingIds.OrderBy(id => id), storedSettings.Select(row => row.Id).OrderBy(id => id));
        Assert.Equal(settingUuids.OrderBy(id => id), storedSettings.Select(row => row.Uuid).OrderBy(id => id));
        Assert.Equal(eventIds.OrderBy(id => id), storedEvents.Select(row => row.Id).OrderBy(id => id));
        Assert.Equal(eventUuids.OrderBy(id => id), storedEvents.Select(row => row.Uuid).OrderBy(id => id));
    }

    [Fact]
    public async Task DictionaryUpdateDeletesRemovedKeysAndInsertsNewKeys()
    {
        var (plays, users, settings, events, play) = await Seeded();
        var theme = (await settings.Read().ToListAsync()).Single(row => row.Name == "theme" && row.UserId == 11);
        var loaded = await plays.ReadSingle(new Where("Id", eq, play.Id));
        loaded!.Finished = "2026-01-01T00:00:00Z";
        var user = loaded.Users.Single(row => row.UserId == 11);
        user.Settings = new Dictionary<string, string> { ["theme"] = "light", ["locale"] = "en" };
        await plays.Update(loaded);
        var userEleven = (await settings.Read().ToListAsync()).Where(row => row.UserId == 11).ToList();
        Assert.Equal(2, userEleven.Count);
        Assert.Equal(theme.Id, userEleven.Single(row => row.Name == "theme").Id);
        Assert.Equal("light", userEleven.Single(row => row.Name == "theme").Value);
        Assert.Contains(userEleven, row => row.Name == "locale");
        Assert.DoesNotContain(userEleven, row => row.Name == "lives");
    }

    [Fact]
    public async Task ListUpdateDeletesAnEventDroppedFromBothLists()
    {
        var (plays, _, _, events, play) = await Seeded();
        var stored = await events.Read().ToListAsync();
        var dropId = stored[0].Id;
        var keepId = stored[1].Id;
        var loaded = await plays.ReadSingle(new Where("Id", eq, play.Id));
        loaded!.Finished = "2026-01-01T00:00:00Z";
        loaded.UserEvents = [.. loaded.UserEvents.Where(row => row.Id != dropId)];
        foreach (var user in loaded.Users)
            user.Events = [.. user.Events.Where(row => row.Id != dropId)];
        await plays.Update(loaded);
        var remaining = await events.Read().ToListAsync();
        Assert.Single(remaining);
        Assert.Equal(keepId, remaining[0].Id);
    }

    async Task<(CRUDRepository<Play> Plays, CRUDRepository<PlayUser> Users, CRUDRepository<PlayUserSetting> Settings, CRUDRepository<PlayUserEvent> Events, Play Play)> Seeded()
    {
        var ds = Datasource.Default;
        var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await command.Execute(new Native("CREATE TABLE plays (id INTEGER PRIMARY KEY AUTOINCREMENT, finished TEXT)"));
        await command.Execute(new Native("CREATE TABLE play_users (id INTEGER PRIMARY KEY AUTOINCREMENT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL)"));
        await command.Execute(new Native("CREATE TABLE play_user_settings (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL)"));
        await command.Execute(new Native("CREATE TABLE play_user_events (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL, created TEXT NOT NULL, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL)"));
        var plays = Open<Play>(connection, "plays");
        var users = Open<PlayUser>(connection, "play_users");
        var settings = Open<PlayUserSetting>(connection, "play_user_settings", SettingSchema);
        var events = Open<PlayUserEvent>(connection, "play_user_events", EventSchema);
        var play = await plays.Create(new Play { Finished = "open" });
        foreach (var userId in new long[] { 11, 12 })
        {
            await users.Create(new PlayUser { PlayId = play.Id, UserId = userId });
            foreach (var (name, value) in new[] { ("theme", "dark"), ("lives", "3") })
            {
                await settings.Create(new PlayUserSetting
                {
                    PlayId = play.Id,
                    UserId = userId,
                    Name = name,
                    Value = value,
                    Uuid = $"set-{userId}-{name}",
                });
            }
            await events.Create(new PlayUserEvent
            {
                PlayId = play.Id,
                UserId = userId,
                Name = "join",
                Uuid = $"evt-{userId}",
                Created = "2020-01-01T00:00:00Z",
            });
        }
        users.AddEnriched(
            new("Settings", "PlayId", "PlayId", "Value", EnrichmentPropertyType.Dictionary, DictionaryKey: "Name",
                Keys: [new EnrichmentMatch("PlayId", "PlayId"), new EnrichmentMatch("UserId", "UserId")]),
            settings);
        users.AddEnriched(
            new("Events", "PlayId", "PlayId", Type: EnrichmentPropertyType.List,
                Keys: [new EnrichmentMatch("PlayId", "PlayId"), new EnrichmentMatch("UserId", "UserId")]),
            events);
        plays.AddEnriched(new("Users", "Id", "PlayId", Type: EnrichmentPropertyType.List), users);
        plays.AddEnriched(new("UserEvents", "Id", "PlayId", Type: EnrichmentPropertyType.List), events);
        return (plays, users, settings, events, play);
    }
}
