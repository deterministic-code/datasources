using Datasources;
using Datasources.Memory;
using static Datasources.Cmp;

namespace Datasources.Tests;

public class CRUDRepositoryTests
{
    sealed class UserType
    {
        public long Id { get; set; }
        public string Name { get; set; } = "";
    }

    sealed class Pref
    {
        public string Locale { get; set; } = "";
        public string Timezone { get; set; } = "";
    }

    sealed class Setting
    {
        public long Id { get; set; }
        public long ParentId { get; set; }
        public string Name { get; set; } = "";
        public string Value { get; set; } = "";
    }

    sealed class NotedSetting
    {
        public long Id { get; set; }
        public long ParentId { get; set; }
        public string Name { get; set; } = "";
        public string Note { get; set; } = "";
        public string Value { get; set; } = "";
    }

    sealed class PrefRow
    {
        public long Id { get; set; }
        public Guid Uuid { get; set; } = Guid.NewGuid();
        public long ParentId { get; set; }
        public string Name { get; set; } = "";
        public string Locale { get; set; } = "";
        public string Timezone { get; set; } = "";
    }

    sealed class Host
    {
        public long Id { get; set; }
        public string Label { get; set; } = "";
        public Dictionary<string, string> Settings { get; set; } = [];
        public Dictionary<string, Pref> Prefs { get; set; } = [];
    }

    sealed class Parent
    {
        public long Id { get; set; }
        public UserType Type { get; set; } = new();
        public string TypeName { get; set; } = "";
        public List<Child> Children { get; set; } = [];
    }

    sealed class Child
    {
        public long Id { get; set; }
        public long ParentId { get; set; }
        public UserType Type { get; set; } = new();
        public string TypeName { get; set; } = "";
        public string Label { get; set; } = "";
        public List<Note> Notes { get; set; } = [];
    }

    sealed class Note
    {
        public long Id { get; set; }
        public long ChildId { get; set; }
        public string Text { get; set; } = "";
    }

    sealed class Tagged
    {
        public long Id { get; set; }
        public string Label { get; set; } = "";
        public List<Tag> Tags { get; set; } = [];
    }

    sealed class Tag
    {
        public long Id { get; set; }
        public string Name { get; set; } = "";
    }

    sealed class ParentTag
    {
        public long Id { get; set; }
        public long ParentId { get; set; }
        public long TagId { get; set; }
    }

    sealed class Named
    {
        public long Id { get; set; }
        public string TypeName { get; set; } = "";
    }

    sealed class Category
    {
        public long Id { get; set; }
        public string Name { get; set; } = "";
        public Category? Parent { get; set; }
    }

    static readonly ChangeCasingMapper Snake = new(Casing.Pascal, Casing.Snake);

    static readonly DictionaryMapper<string> References = new(new Dictionary<string, string>
    {
        ["Type"] = "type_id",
    });

    static readonly IMapper<string, string> Columns = new TransformMapper<string, string>(
        name => References.Map(name) is var mapped && mapped != name ? mapped : Snake.Map(name),
        name => References.ReverseMap(name) is var from && from != name ? from : Snake.ReverseMap(name));

    [Fact]
    public async Task UpdateKeepsExplicitEmptyStringOnNullable()
    {
        var connection = new MemoryDriver().Connection(null);
        var repo = new CRUDRepository<Dictionary<string, Value>>(connection, new CRUDRepositoryOptions<Dictionary<string, Value>>
        {
            Schema = new Schema(new Dictionary<string, SchemaColumn>
            {
                ["id"] = new("integer"),
                ["note"] = new("string", Nullable: true),
            }),
            UpdateProperties = ["note"],
        });
        await repo.Create(new Row { ["id"] = 1, ["note"] = "side" });
        await repo.Update(new Row { ["id"] = 1, ["note"] = "" });
        Assert.Equal("", (await repo.ReadSingle())!["note"]);
    }

    [Fact]
    public async Task CreateOpensAClosedConnection()
    {
        var connection = new MemoryDriver().Connection(null);
        Assert.False(connection.IsOpen);
        var created = await new CRUDRepository<Dictionary<string, Value>>(connection)
            .Create(new Row { ["id"] = 1, ["name"] = "Ada" });
        Assert.True(connection.IsOpen);
        Assert.Equal(new Value.Int(1), created["id"]);
    }

    [Fact]
    public async Task ReadOpensAClosedConnection()
    {
        var connection = new MemoryDriver().Connection(null);
        Assert.False(connection.IsOpen);
        Assert.Empty(await new ReadonlyRepository<Dictionary<string, Value>>(connection).Read().ToListAsync());
        Assert.True(connection.IsOpen);
    }

    [Fact]
    public async Task CreateWritesChildrenStampsFkAndSkipsSelect()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var typesRepo = Open<UserType>(connection);
        var childrenRepo = Open<Child>(connection);
        var type = await typesRepo.Create(new UserType { Name = "person" });
        Assert.True(type.Id > 0);
        Repo(parentsRepo, typesRepo, childrenRepo);
        var created = await parentsRepo.Create(new Parent
        {
            Type = new UserType { Id = type.Id },
            Children = [new Child { Label = "a" }, new Child { Label = "b" }]
        });
        Assert.True(created.Id > 0);
        var parent = Assert.Single(await parentsRepo.Read().ToListAsync());
        Assert.Equal(created.Id, parent.Id);
        var children = await childrenRepo.Read().ToListAsync();
        Assert.Equal(2, children.Count);
        Assert.All(children, child => Assert.Equal(parent.Id, child.ParentId));
        Assert.Equal(["a", "b"], children.Select(child => child.Label));
        Assert.Equal("person", Assert.Single(await typesRepo.Read().ToListAsync()).Name);
    }

    [Fact]
    public async Task CreateAppliesGeneratedParentIdBeforeChildFks()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var created = await parentsRepo.Create(new Parent { Children = [new Child { Label = "n" }] });
        Assert.True(created.Id > 0);
        var parent = Assert.Single(await parentsRepo.Read().ToListAsync());
        var child = Assert.Single(await childrenRepo.Read().ToListAsync());
        Assert.Equal(created.Id, parent.Id);
        Assert.Equal(parent.Id, child.ParentId);
    }

    [Fact]
    public async Task CreateChildrenRequiresParentId()
    {
        var connection = await Setup();
        var childrenRepo = Open<Child>(connection);
        var error = await Assert.ThrowsAsync<DatasourceException>(() =>
            new DefaultCreateEnrichmentStrategy<Parent>().CreateChildren(
                childrenRepo,
                new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List),
                new Parent { Children = [new Child { Label = "a" }] }));
        Assert.Contains("requires \"Id\"", error.Message);
        Assert.Empty(await childrenRepo.Read().ToListAsync());
    }

    [Fact]
    public async Task CreateChildrenStampsParentIdAndCreates()
    {
        var connection = await Setup();
        var childrenRepo = Open<Child>(connection);
        await new DefaultCreateEnrichmentStrategy<Parent>().CreateChildren(
            childrenRepo,
            new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List),
            new Parent { Id = 7, Children = [new Child { Label = "a" }] });
        var child = Assert.Single(await childrenRepo.Read().ToListAsync());
        Assert.Equal(7, child.ParentId);
        Assert.Equal("a", child.Label);
    }

    [Fact]
    public async Task RoundTripsStringAndObjectDictionaries()
    {
        var connection = await Setup();
        var hostsRepo = Open<Host>(connection);
        var settingsRepo = Open<Setting>(connection, schema: SettingSchema);
        var prefsRepo = Open<PrefRow>(connection, schema: PrefSchema);
        hostsRepo.AddEnriched(new("Settings", "Id", "ParentId", "Value", EnrichmentPropertyType.Dictionary, DictionaryKey: "Name"), settingsRepo);
        hostsRepo.AddEnriched(new("Prefs", "Id", "ParentId", Type: EnrichmentPropertyType.Dictionary, DictionaryKey: "Name"), prefsRepo);
        var created = await hostsRepo.Create(new Host
        {
            Label = "ada",
            Settings = { ["theme"] = "dark", ["density"] = "comfortable" },
            Prefs =
            {
                ["home"] = new Pref { Locale = "en-GB", Timezone = "Europe/London" },
                ["travel"] = new Pref { Locale = "en-US", Timezone = "America/New_York" },
            },
        });
        Assert.True(created.Id > 0);
        var loaded = await hostsRepo.ReadSingle();
        Assert.Equal(new Dictionary<string, string> { ["theme"] = "dark", ["density"] = "comfortable" }, loaded!.Settings);
        Assert.Equal("en-GB", loaded.Prefs["home"].Locale);
        Assert.Equal("Europe/London", loaded.Prefs["home"].Timezone);
        Assert.Equal("en-US", loaded.Prefs["travel"].Locale);
        await hostsRepo.Update(new Host
        {
            Id = created.Id,
            Label = "ada",
            Settings = { ["theme"] = "light", ["locale"] = "en" },
            Prefs =
            {
                ["home"] = new Pref { Locale = "en-GB", Timezone = "Europe/Paris" },
                ["work"] = new Pref { Locale = "en-US", Timezone = "America/New_York" },
            },
        });
        var updated = await hostsRepo.ReadSingle();
        Assert.Equal(new Dictionary<string, string> { ["theme"] = "light", ["locale"] = "en" }, updated!.Settings);
        Assert.False(updated.Settings.ContainsKey("density"));
        Assert.Equal("Europe/Paris", updated.Prefs["home"].Timezone);
        Assert.False(updated.Prefs.ContainsKey("travel"));
        Assert.Equal("en-US", updated.Prefs["work"].Locale);
    }

    [Fact]
    public async Task StringDictionaryWithoutRelatedPropertyReadsValueColumn()
    {
        var connection = await Setup();
        var hostsRepo = Open<Host>(connection);
        var settingsRepo = Open<NotedSetting>(connection, schema: new Schema(new Dictionary<string, SchemaColumn>
        {
            ["Id"] = new("integer", IsId: true),
            ["ParentId"] = new("integer"),
            ["Name"] = new("string"),
            ["Note"] = new("string"),
            ["Value"] = new("string"),
        }));
        var host = await hostsRepo.Create(new Host { Label = "ada" });
        Assert.True(host.Id > 0);
        await settingsRepo.Create(new NotedSetting { ParentId = host.Id, Name = "theme", Note = "side", Value = "dark" });
        hostsRepo.AddEnriched(new("Settings", "Id", "ParentId", "Value", EnrichmentPropertyType.Dictionary, DictionaryKey: "Name"), settingsRepo);
        var loaded = await hostsRepo.ReadSingle();
        Assert.Equal("dark", loaded!.Settings["theme"]);
    }

    [Fact]
    public async Task UpdateReplaceSyncsChildren()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var parent = await parentsRepo.Create(new Parent());
        Assert.True(parent.Id > 0);
        var kept = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        Assert.True(kept.Id > 0);
        var dropped = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "b" });
        Assert.True(dropped.Id > 0);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var updated = await parentsRepo.Update(new Parent
        {
            Id = parent.Id,
            Children =
            [
                new Child { Id = kept.Id, Label = "aa" },
                new Child { Label = "c" }
            ]
        });
        Assert.Equal(1, updated.RowsAffected);
        var children = await childrenRepo.Read().ToListAsync();
        Assert.Equal(2, children.Count);
        Assert.Equal("aa", children.Single(child => child.Id == kept.Id).Label);
        Assert.Equal("c", children.Single(child => child.Id != kept.Id).Label);
        Assert.All(children, child => Assert.Equal(parent.Id, child.ParentId));
    }

    [Fact]
    public async Task CascadeUpdateDeletesChildrenAndRecreates()
    {
        var connection = await Setup();
        var parentsRepo = Open(connection, new DefaultWriteEnrichmentStrategy<Parent>(update: new CascadeDeleteUpdateEnrichmentStrategy<Parent>()));
        var childrenRepo = Open<Child>(connection);
        var notesRepo = Open<Note>(connection);
        var parent = await parentsRepo.Create(new Parent());
        Assert.True(parent.Id > 0);
        var child = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        Assert.True(child.Id > 0);
        var other = await childrenRepo.Create(new Child { Label = "other" });
        Assert.True(other.Id > 0);
        var note = await notesRepo.Create(new Note { ChildId = child.Id, Text = "n" });
        Assert.True(note.Id > 0);
        childrenRepo.AddEnriched(new("Notes", "Id", "ChildId", Type: EnrichmentPropertyType.List), notesRepo);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var updated = await parentsRepo.Update(new Parent
        {
            Id = parent.Id,
            Children = [new Child { Id = child.Id, Label = "fresh" }]
        });
        Assert.Equal(1, updated.RowsAffected);
        var created = (await childrenRepo.Read().ToListAsync()).Single(row => row.Label == "fresh");
        Assert.Equal(child.Id, created.Id);
        Assert.Equal("fresh", created.Label);
        Assert.Equal(parent.Id, created.ParentId);
        Assert.Empty(await notesRepo.Read().ToListAsync());
    }

    [Fact]
    public async Task CascadeUpdateReplacesLinksAndKeepsRelated()
    {
        var connection = await Setup();
        var parentsRepo = Open(connection, new DefaultWriteEnrichmentStrategy<Tagged>(update: new CascadeDeleteUpdateEnrichmentStrategy<Tagged>()));
        var tagsRepo = Open<Tag>(connection);
        var linksRepo = Open<ParentTag>(connection);
        var parent = await parentsRepo.Create(new Tagged());
        Assert.True(parent.Id > 0);
        var keep = await tagsRepo.Create(new Tag { Name = "keep" });
        Assert.True(keep.Id > 0);
        var drop = await tagsRepo.Create(new Tag { Name = "drop" });
        Assert.True(drop.Id > 0);
        var oldLink = await linksRepo.Create(new ParentTag { ParentId = parent.Id, TagId = keep.Id });
        Assert.True(oldLink.Id > 0);
        var droppedLink = await linksRepo.Create(new ParentTag { ParentId = parent.Id, TagId = drop.Id });
        Assert.True(droppedLink.Id > 0);
        var leftover = await linksRepo.Create(new ParentTag { TagId = keep.Id });
        Assert.True(leftover.Id > 0);
        parentsRepo.AddLinked(new("Tags", "Id", "Id", Association: new("ParentId", "TagId")), tagsRepo, linksRepo);
        var updated = await parentsRepo.Update(new Tagged { Id = parent.Id, Label = "p", Tags = [new Tag { Id = keep.Id }] });
        Assert.Equal(1, updated.RowsAffected);
        var link = Assert.Single(await linksRepo.Read().ToListAsync(), row => row.ParentId == parent.Id);
        Assert.Equal(keep.Id, link.TagId);
        Assert.Equal(parent.Id, link.ParentId);
        Assert.NotEqual(oldLink.Id, link.Id);
        Assert.Equal(2, (await tagsRepo.Read().ToListAsync()).Count);
    }

    [Fact]
    public async Task CreateResolvesLinkedRelatedProperty()
    {
        var connection = await Setup();
        var parentsRepo = Open<Tagged>(connection);
        var tagsRepo = Open<Tag>(connection);
        var linksRepo = Open<ParentTag>(connection);
        var admin = await tagsRepo.Create(new Tag { Name = "admin" });
        Assert.True(admin.Id > 0);
        parentsRepo.AddLinked(new("Tags", "Id", "Id", "Name", Association: new("ParentId", "TagId")), tagsRepo, linksRepo);
        var parent = await parentsRepo.Create(new Tagged { Tags = [new Tag { Name = "admin" }] });
        Assert.True(parent.Id > 0);
        var link = Assert.Single(await linksRepo.Read().ToListAsync());
        Assert.Equal(parent.Id, link.ParentId);
        Assert.Equal(admin.Id, link.TagId);
        Assert.Equal("admin", Assert.Single(await tagsRepo.Read().ToListAsync()).Name);
    }

    [Fact]
    public async Task DeleteCascadesChildrenThenParent()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var notesRepo = Open<Note>(connection);
        var parent = await parentsRepo.Create(new Parent());
        Assert.True(parent.Id > 0);
        var child = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        Assert.True(child.Id > 0);
        var note = await notesRepo.Create(new Note { ChildId = child.Id, Text = "n" });
        Assert.True(note.Id > 0);
        var other = await notesRepo.Create(new Note { Text = "other" });
        Assert.True(other.Id > 0);
        childrenRepo.AddEnriched(new("Notes", "Id", "ChildId", Type: EnrichmentPropertyType.List), notesRepo);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var removed = await parentsRepo.Delete(new Parent { Id = parent.Id });
        Assert.Equal(1, removed.RowsAffected);
        Assert.Empty(await parentsRepo.Read().ToListAsync());
        Assert.Empty(await childrenRepo.Read().ToListAsync());
        Assert.Equal("other", Assert.Single(await notesRepo.Read().ToListAsync()).Text);
    }

    [Fact]
    public async Task RequireOneRowUpdateDoesNotWriteChildrenWhenTheParentMisses()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var parent = await parentsRepo.Create(new Parent());
        var kept = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var error = await Assert.ThrowsAsync<DatasourceException>(() => parentsRepo.Update(
            new Parent { Id = parent.Id, Children = [new Child { Label = "stale" }] },
            new Where("Id", eq, Value.From(-1L)),
            new CRUDWriteOptions { RequireOneRow = true }));
        Assert.Contains("Update affected 0 rows", error.Message);
        Assert.Equal("a", Assert.Single(await childrenRepo.Read().ToListAsync()).Label);
        Assert.Equal(kept.Id, Assert.Single(await childrenRepo.Read().ToListAsync()).Id);
    }

    [Fact]
    public async Task RequireOneRowUpdateStillReplaceSyncsChildrenWhenTheParentMatches()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var parent = await parentsRepo.Create(new Parent());
        var kept = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var updated = await parentsRepo.Update(
            new Parent { Id = parent.Id, Children = [new Child { Id = kept.Id, Label = "aa" }, new Child { Label = "c" }] },
            new Where("Id", eq, Value.From(parent.Id)),
            new CRUDWriteOptions { RequireOneRow = true });
        Assert.Equal(1, updated.RowsAffected);
        var children = await childrenRepo.Read().ToListAsync();
        Assert.Equal(2, children.Count);
        Assert.Equal("aa", children.Single(child => child.Id == kept.Id).Label);
    }

    [Fact]
    public async Task RequireOneRowDeleteRollsBackChildrenWhenTheParentMisses()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var parent = await parentsRepo.Create(new Parent());
        await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var error = await Assert.ThrowsAsync<DatasourceException>(() => parentsRepo.Delete(
            new Parent { Id = parent.Id },
            new Where("Id", eq, Value.From(-1L)),
            new CRUDWriteOptions { RequireOneRow = true }));
        Assert.Contains("Delete affected 0 rows", error.Message);
        Assert.Equal(parent.Id, Assert.Single(await parentsRepo.Read().ToListAsync()).Id);
        Assert.Equal("a", Assert.Single(await childrenRepo.Read().ToListAsync()).Label);
    }

    [Fact]
    public async Task RequireOneRowDeleteRemovesChildrenWhenTheParentMatches()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var parent = await parentsRepo.Create(new Parent());
        await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var removed = await parentsRepo.Delete(
            new Parent { Id = parent.Id },
            new Where("Id", eq, Value.From(parent.Id)),
            new CRUDWriteOptions { RequireOneRow = true });
        Assert.Equal(1, removed.RowsAffected);
        Assert.Empty(await parentsRepo.Read().ToListAsync());
        Assert.Empty(await childrenRepo.Read().ToListAsync());
    }

    [Fact]
    public async Task UpdateWithoutRequireOneRowStillWritesChildrenWhenTheParentMisses()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var parent = await parentsRepo.Create(new Parent());
        await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var updated = await parentsRepo.Update(
            new Parent { Id = parent.Id, Children = [new Child { Label = "stale" }] },
            new Where("Id", eq, Value.From(-1L)));
        Assert.Equal(0, updated.RowsAffected);
        Assert.Equal("stale", Assert.Single(await childrenRepo.Read().ToListAsync()).Label);
    }

    [Fact]
    public async Task TwoArgumentUpdateOnInterfaceStillWrites()
    {
        var connection = await Setup();
        ICRUDRepository<Named> repo = Open<Named>(connection);
        var created = await repo.Create(new Named { TypeName = "a" });
        created.TypeName = "b";
        var updated = await repo.Update(created, null);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal("b", (await repo.ReadSingleById(created.Id))!.TypeName);
    }

    [Fact]
    public async Task DeleteStrategyCanSkipChildren()
    {
        var connection = await Setup();
        var childrenRepo = Open<Child>(connection);
        var parentsRepo = Open(connection, new DefaultWriteEnrichmentStrategy<Parent>(new SkipDelete<Parent>()));
        var parent = await parentsRepo.Create(new Parent());
        Assert.True(parent.Id > 0);
        var child = await childrenRepo.Create(new Child { ParentId = parent.Id, Label = "a" });
        Assert.True(child.Id > 0);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var removed = await parentsRepo.Delete(new Parent { Id = parent.Id });
        Assert.Equal(1, removed.RowsAffected);
        Assert.Empty(await parentsRepo.Read().ToListAsync());
        Assert.Equal("a", Assert.Single(await childrenRepo.Read().ToListAsync()).Label);
    }

    [Fact]
    public async Task NestedManyWritesAndNestedSelectIsSkipped()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var notesRepo = Open<Note>(connection);
        var childTypesRepo = Open<UserType>(connection);
        var home = await childTypesRepo.Create(new UserType { Name = "home" });
        Assert.True(home.Id > 0);
        childrenRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), childTypesRepo);
        childrenRepo.AddEnriched(new("Notes", "Id", "ChildId", Type: EnrichmentPropertyType.List), notesRepo);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        var created = await parentsRepo.Create(new Parent
        {
            Children =
            [
                new Child
                {
                    Type = new UserType { Id = home.Id },
                    Label = "a",
                    Notes = [new Note { Text = "hi" }]
                }
            ]
        });
        Assert.True(created.Id > 0);
        var note = Assert.Single(await notesRepo.Read().ToListAsync());
        var child = Assert.Single(await childrenRepo.Read().ToListAsync());
        Assert.Equal("hi", note.Text);
        Assert.Equal(child.Id, note.ChildId);
        Assert.Equal("home", Assert.Single(await childTypesRepo.Read().ToListAsync()).Name);
    }

    [Fact]
    public async Task ManyReadonlyViaThrows()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), Read<Child>(connection));
        var error = await Assert.ThrowsAsync<DatasourceException>(() =>
            parentsRepo.Create(new Parent { Children = [new Child { Label = "a" }] }));
        Assert.Contains("Children", error.Message);
    }

    [Fact]
    public async Task CreateCopiesNestedObjectId()
    {
        var connection = await Setup();
        var schema = new Schema(new Dictionary<string, SchemaColumn>
        {
            ["Id"] = new("integer", IsId: true),
            ["Name"] = new("string"),
        });
        var repo = new CRUDRepository<Category>(connection, new CRUDRepositoryOptions<Category>
        {
            Ids = ["Id"],
            PropertyMappings = Snake,
            Schema = schema,
            ReadProperties = ["Id", "ParentId", "Name"],
        });
        var root = await repo.Create(new Category { Name = "food" });
        repo.AddEnriched(new("Parent", "ParentId", "Id"), new CRUDRepository<Category>(connection, new CRUDRepositoryOptions<Category>
        {
            Ids = ["Id"],
            PropertyMappings = Snake,
            Schema = schema,
            ReadProperties = ["Id", "ParentId", "Name"],
        }));
        await repo.Create(new Category { Name = "fruit", Parent = new Category { Id = root.Id } });
        var loaded = Assert.Single(await repo.Read().ToListAsync(), item => item.Name == "fruit");
        Assert.Equal(root.Id, loaded.Parent?.Id);
    }

    [Fact]
    public async Task CreateResolvesLookupName()
    {
        var texts = new List<string>();
        var connection = new RecordingConnection(await Setup(), texts);
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = Open<Parent>(connection);
        await typesRepo.Create(new UserType { Name = "work" });
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        var created = await parentsRepo.Create(new Parent { TypeName = "work" });
        Assert.True(created.Id > 0);
        Assert.Equal("work", created.TypeName);
        Assert.Equal("work", (await parentsRepo.ReadSingle())!.TypeName);
        var insert = Assert.Single(texts, text => text.StartsWith("INSERT INTO Parent ", StringComparison.Ordinal));
        Assert.Equal(1, ColumnsOf(insert).Count(name => name == "type_id"));
    }

    [Fact]
    public async Task UpdateResolvesLookupName()
    {
        var connection = await Setup();
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = Open<Parent>(connection);
        var home = await typesRepo.Create(new UserType { Name = "home" });
        await typesRepo.Create(new UserType { Name = "work" });
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        var created = await parentsRepo.Create(new Parent { Type = new UserType { Id = home.Id } });
        await parentsRepo.Update(new Parent { Id = created.Id, TypeName = "work" });
        Assert.Equal("work", (await parentsRepo.ReadSingle())!.TypeName);
    }

    [Fact]
    public async Task CreateKeepsExistingLookupKey()
    {
        var connection = await Setup();
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = Open<Parent>(connection);
        var home = await typesRepo.Create(new UserType { Name = "home" });
        await typesRepo.Create(new UserType { Name = "work" });
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        await parentsRepo.Create(new Parent { Type = new UserType { Id = home.Id }, TypeName = "work" });
        Assert.Equal("home", (await parentsRepo.ReadSingle())!.TypeName);
        Assert.Equal(2, (await typesRepo.Read().ToListAsync()).Count);
    }

    [Fact]
    public async Task CreateThrowsWhenTwoKeysMapToOneColumn()
    {
        var connection = await Setup();
        var repo = new CRUDRepository<Row>(connection, new CRUDRepositoryOptions<Row>
        {
            PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
            {
                ["left"] = "slot",
                ["right"] = "slot",
            }),
        });
        var error = await Assert.ThrowsAsync<DatasourceException>(() =>
            repo.Create(new Row { ["id"] = 1, ["left"] = 1, ["right"] = 2 }));
        Assert.Contains("slot", error.Message);
    }

    [Fact]
    public async Task CreateResolvesLookupNameWithoutSourceProperty()
    {
        var connection = await Setup();
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = Open<Named>(connection);
        await typesRepo.Create(new UserType { Name = "work" });
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        var created = await parentsRepo.Create(new Named { TypeName = "work" });
        Assert.True(created.Id > 0);
        Assert.Equal("work", created.TypeName);
        Assert.Equal("work", (await parentsRepo.ReadSingle())!.TypeName);
    }

    [Fact]
    public async Task CreateUnknownLookupNameThrows()
    {
        var connection = await Setup();
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = Open<Parent>(connection);
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        var error = await Assert.ThrowsAsync<DatasourceException>(() =>
            parentsRepo.Create(new Parent { TypeName = "missing" }));
        Assert.Contains("TypeName", error.Message);
    }

    [Fact]
    public async Task CreateMissingRequiredLookupThrows()
    {
        var connection = await Setup();
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = new CRUDRepository<Parent>(connection, new CRUDRepositoryOptions<Parent>
        {
            Ids = ["Id"],
            PropertyMappings = Columns,
            Schema = new Schema(new Dictionary<string, SchemaColumn>
            {
                ["Id"] = new("integer", IsId: true),
                ["TypeName"] = new("string"),
            }),
        });
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        var error = await Assert.ThrowsAsync<DatasourceException>(() => parentsRepo.Create(new Parent()));
        Assert.Contains("TypeName", error.Message);
    }

    [Fact]
    public async Task CreateMissingNullableLookupSkips()
    {
        var connection = await Setup();
        var typesRepo = Open<UserType>(connection);
        var parentsRepo = new CRUDRepository<Parent>(connection, new CRUDRepositoryOptions<Parent>
        {
            Ids = ["Id"],
            PropertyMappings = Columns,
            Schema = new Schema(new Dictionary<string, SchemaColumn>
            {
                ["Id"] = new("integer", IsId: true),
                ["TypeName"] = new("string", Nullable: true),
            }),
        });
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        var created = await parentsRepo.Create(new Parent());
        Assert.True(created.Id > 0);
    }

    [Fact]
    public async Task NestedChildResolvesLookupName()
    {
        var connection = await Setup();
        var parentsRepo = Open<Parent>(connection);
        var childrenRepo = Open<Child>(connection);
        var childTypesRepo = Open<UserType>(connection);
        await childTypesRepo.Create(new UserType { Name = "home" });
        childrenRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), childTypesRepo);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
        await parentsRepo.Create(new Parent
        {
            Children = [new Child { TypeName = "home", Label = "a" }]
        });
        var child = Assert.Single(await childrenRepo.Read().ToListAsync());
        Assert.Equal("a", child.Label);
        Assert.Equal("home", (await childrenRepo.ReadSingle())!.TypeName);
    }

    [Fact]
    public async Task GetStillEnriches()
    {
        var org = new Row { ["name"] = "org" };
        var typesConnection = await Setup(org);
        var typesRepo = Read<UserType>(typesConnection);
        var parent = new Row { ["type_id"] = org["id"] };
        var connection = await Setup(parent);
        var parentsRepo = Open<Parent>(connection);
        var childrenConnection = await Setup(new Row { ["parent_id"] = parent["id"], ["label"] = "a" });
        var childrenRepo = Read<Child>(childrenConnection);
        Repo(parentsRepo, typesRepo, childrenRepo);
        var item = await parentsRepo.ReadSingle();
        Assert.Equal("org", item!.TypeName);
        Assert.Equal("a", Assert.Single(item.Children).Label);
    }

    sealed class SkipDelete<T> : DeleteEnrichmentStrategy<T>
    {
        public override Task DeleteChildren<TChild>(
            ICRUDRepository<TChild> _writer,
            Enrichment _enrichment,
            T _parent,
            Func<IReadOnlyList<TChild>, Task> _deleteNested) =>
            Task.CompletedTask;

        public override Task DeleteLinked<TChild>(ICRUDRepository<TChild> _writer, Enrichment _enrichment, T _parent) =>
            Task.CompletedTask;
    }

    static void Repo(
        CRUDRepository<Parent> parentsRepo,
        IReadonlyRepository<UserType> typesRepo,
        IReadonlyRepository<Child> childrenRepo)
    {
        parentsRepo.AddEnriched(new("TypeName", "Type", "Id", "Name"), typesRepo);
        parentsRepo.AddEnriched(new("Children", "Id", "ParentId", Type: EnrichmentPropertyType.List), childrenRepo);
    }

    static readonly Schema SettingSchema = new(new Dictionary<string, SchemaColumn>
    {
        ["Id"] = new("integer", IsId: true),
        ["ParentId"] = new("integer"),
        ["Name"] = new("string"),
        ["Value"] = new("string"),
    });

    static readonly Schema PrefSchema = new(new Dictionary<string, SchemaColumn>
    {
        ["Id"] = new("integer", IsId: true),
        ["Uuid"] = new("uuid"),
        ["ParentId"] = new("integer"),
        ["Name"] = new("string"),
        ["Locale"] = new("string"),
        ["Timezone"] = new("string"),
    });

    static CRUDRepository<T> Open<T>(IConnection connection, IWriteEnrichmentStrategy<T>? write = null, Schema? schema = null) where T : new() =>
        new(connection, new CRUDRepositoryOptions<T>
        {
            Ids = ["Id"],
            PropertyMappings = Columns,
            Write = write,
            Schema = schema,
        });

    static ReadonlyRepository<T> Read<T>(IConnection connection) where T : new() =>
        new(connection, new ReadonlyRepositoryMappingOptions<T> { PropertyMappings = Columns });

    static async Task<IConnection> Setup(params Row[] rows)
    {
        var connection = new MemoryDriver().Connection(null);
        await connection.Open();
        foreach (var row in rows)
        {
            var response = await connection.CreateCommand().Execute(
                "insert",
                [.. row.Select(pair => new Parameter(pair.Key, pair.Value))]);
            row["id"] = response.Result;
        }
        return connection;
    }

    static IReadOnlyList<string> ColumnsOf(string sql)
    {
        var open = sql.IndexOf('(');
        var close = sql.IndexOf(')', open + 1);
        return sql[(open + 1)..close].Split(", ", StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries);
    }

    sealed class RecordingConnection(IConnection inner, List<string> texts) : IConnection
    {
        public string Provider => inner.Provider;
        public bool IsOpen => inner.IsOpen;
        public ICommand CreateCommand() => new RecordingCommand(inner.CreateCommand(), texts);
        public Task Open() => inner.Open();
        public Task Close() => inner.Close();
        public Task<ITransaction> StartTransaction(IsolationLevel isolation = IsolationLevel.Serializable) =>
            inner.StartTransaction(isolation);
    }

    sealed class RecordingCommand(ICommand inner, List<string> texts) : ICommand
    {
        public IConnection Connection => inner.Connection;
        public Schema? Schema { get => inner.Schema; set => inner.Schema = value; }
        public ICommand AddMiddleware(ICommandMiddleware middleware)
        {
            inner.AddMiddleware(middleware);
            return this;
        }
        public Task<IReader<Row>> ExecuteReader(Native text, IReadOnlyList<Parameter>? parameters = null) =>
            inner.ExecuteReader(text, parameters);
        public Task<Response> Execute(Native text, IReadOnlyList<Parameter>? parameters = null) =>
            inner.Execute(text, parameters);
        public Task<Response> Execute(string text, IReadOnlyList<Parameter>? parameters = null) =>
            inner.Execute(text, parameters);
        public Task<IReader<Row>> ExecuteReader(string text, IReadOnlyList<Parameter>? parameters = null) =>
            inner.ExecuteReader(text, parameters);
        public Task<IReader<Row>> ExecuteReader(IStatement statement, IReadOnlyList<Parameter>? parameters = null) =>
            inner.ExecuteReader(statement, parameters);
        public Task<Response> Execute(IStatement statement, IReadOnlyList<Parameter>? parameters = null)
        {
            texts.Add(DefaultStatementTextRenderer.Instance.Render(statement));
            return inner.Execute(statement, parameters);
        }
    }
}
