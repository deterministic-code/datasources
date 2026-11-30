using Datasources;
using Datasources.Memory;

namespace Datasources.Tests;

public class NestedChildUpdateTests
{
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

    static CRUDRepository<T> Open<T>(IConnection connection, Schema? schema = null) where T : new() =>
        new(connection, new CRUDRepositoryOptions<T>
        {
            Ids = ["Id"],
            PropertyMappings = Snake,
            Schema = schema,
        });

    static readonly Schema SettingSchema = new(new Dictionary<string, SchemaColumn>
    {
        ["Id"] = new("integer", IsId: true),
        ["Uuid"] = new("uuid"),
        ["PlayId"] = new("integer"),
        ["UserId"] = new("integer"),
        ["Name"] = new("string"),
        ["Value"] = new("string"),
    });

    static readonly Schema EventSchema = new(new Dictionary<string, SchemaColumn>
    {
        ["Id"] = new("integer", IsId: true),
        ["Uuid"] = new("uuid"),
        ["Created"] = new("datetime"),
        ["PlayId"] = new("integer"),
        ["UserId"] = new("integer"),
        ["Name"] = new("string"),
    });

    static async Task<IConnection> Setup()
    {
        var connection = new MemoryDriver().Connection(null);
        await connection.Open();
        return connection;
    }

    static void Nest(
        CRUDRepository<Play> plays,
        CRUDRepository<PlayUser> users,
        CRUDRepository<PlayUserSetting> settings,
        CRUDRepository<PlayUserEvent> events)
    {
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
    }

    static async Task<(Play Play, long[] SettingIds, string[] SettingUuids, long[] EventIds, string[] EventUuids)> Seed(
        CRUDRepository<Play> plays,
        CRUDRepository<PlayUser> users,
        CRUDRepository<PlayUserSetting> settings,
        CRUDRepository<PlayUserEvent> events)
    {
        var play = await plays.Create(new Play());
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
        return (play, [.. settingIds], [.. settingUuids], [.. eventIds], [.. eventUuids]);
    }

    [Fact]
    public async Task ParentColumnUpdateKeepsNestedDictionaryAndListIds()
    {
        var connection = await Setup();
        var plays = Open<Play>(connection);
        var users = Open<PlayUser>(connection);
        var settings = Open<PlayUserSetting>(connection, SettingSchema);
        var events = Open<PlayUserEvent>(connection, EventSchema);
        var seeded = await Seed(plays, users, settings, events);
        Nest(plays, users, settings, events);
        var play = await plays.ReadSingleById(seeded.Play.Id);
        play!.Finished = "2026-01-01T00:00:00Z";
        await plays.Update(play);
        var storedSettings = await settings.Read().ToListAsync();
        var storedEvents = await events.Read().ToListAsync();
        Assert.Equal(4, storedSettings.Count);
        Assert.Equal(2, storedEvents.Count);
        Assert.Equal(seeded.SettingIds.OrderBy(id => id), storedSettings.Select(row => row.Id).OrderBy(id => id));
        Assert.Equal(seeded.SettingUuids.OrderBy(id => id), storedSettings.Select(row => row.Uuid).OrderBy(id => id));
        Assert.Equal(seeded.EventIds.OrderBy(id => id), storedEvents.Select(row => row.Id).OrderBy(id => id));
        Assert.Equal(seeded.EventUuids.OrderBy(id => id), storedEvents.Select(row => row.Uuid).OrderBy(id => id));
    }

    [Fact]
    public async Task DictionaryUpdateDeletesRemovedKeysAndInsertsNewKeys()
    {
        var connection = await Setup();
        var plays = Open<Play>(connection);
        var users = Open<PlayUser>(connection);
        var settings = Open<PlayUserSetting>(connection, SettingSchema);
        var events = Open<PlayUserEvent>(connection, EventSchema);
        var seeded = await Seed(plays, users, settings, events);
        Nest(plays, users, settings, events);
        var theme = (await settings.Read().ToListAsync()).Single(row => row.Name == "theme" && row.UserId == 11);
        var play = await plays.ReadSingleById(seeded.Play.Id);
        play!.Finished = "2026-01-01T00:00:00Z";
        var user = play.Users.Single(row => row.UserId == 11);
        user.Settings = new Dictionary<string, string> { ["theme"] = "light", ["locale"] = "en" };
        await plays.Update(play);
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
        var connection = await Setup();
        var plays = Open<Play>(connection);
        var users = Open<PlayUser>(connection);
        var settings = Open<PlayUserSetting>(connection, SettingSchema);
        var events = Open<PlayUserEvent>(connection, EventSchema);
        var seeded = await Seed(plays, users, settings, events);
        Nest(plays, users, settings, events);
        var dropId = seeded.EventIds[0];
        var keepId = seeded.EventIds[1];
        var play = await plays.ReadSingleById(seeded.Play.Id);
        play!.Finished = "2026-01-01T00:00:00Z";
        play.UserEvents = [.. play.UserEvents.Where(row => row.Id != dropId)];
        foreach (var user in play.Users)
            user.Events = [.. user.Events.Where(row => row.Id != dropId)];
        await plays.Update(play);
        var stored = await events.Read().ToListAsync();
        Assert.Single(stored);
        Assert.Equal(keepId, stored[0].Id);
    }
}
