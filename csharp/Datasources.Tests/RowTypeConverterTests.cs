using Datasources;

namespace Datasources.Tests;

public class RowTypeConverterTests
{
    public class User
    {
        public long Id { get; set; }
        public string Username { get; set; } = "";
        public bool IsEnabled { get; set; }
        public DateTime Created { get; set; }
    }

    public class Mixed
    {
        public string Label { get; set; } = "";
        public long Count { get; set; }
        public int this[int i] { get => 0; set { } }
    }

    public class WithAttributes
    {
        public long Id { get; set; }
        public Dictionary<string, string> Attributes { get; set; } = [];
    }

    public class WriteOnly
    {
        public long Id { get; set; }
        public int Secret { set { } }
    }

    [Fact]
    public void ConvertAndReverseConvertRoundTrip()
    {
        var created = new DateTime(2020, 1, 2, 3, 4, 5, DateTimeKind.Utc);
        var converter = new MetaDataRowTypeConverter<User>();
        var user = converter.Convert(new Row
        {
            ["Id"] = 7L,
            ["Username"] = "ada",
            ["IsEnabled"] = true,
            ["Created"] = created
        });
        Assert.Equal(7L, user.Id);
        Assert.Equal("ada", user.Username);
        Assert.True(user.IsEnabled);
        Assert.Equal(created, user.Created);
        var row = converter.ReverseConvert(user);
        Assert.Equal(new Value.Int(7), row["Id"]);
        Assert.Equal(new Value.Text("ada"), row["Username"]);
    }

    [Fact]
    public void MapsDictionaryRows()
    {
        var converter = new MetaDataRowTypeConverter<Dictionary<string, Value>>();
        var dest = converter.Convert(new Row { ["display_name"] = "a" });
        Assert.Equal(new Value.Text("a"), dest["display_name"]);
        Assert.Equal(new Value.Text("a"), converter.ReverseConvert(dest)["display_name"]);
    }

    sealed class Counted
    {
        public int id { get; set; }
    }

    [Fact]
    public void ThrowsWhenTextAssignedToLong()
    {
        var ex = Assert.Throws<DatasourceException>(() => new MetaDataRowTypeConverter<User>().Convert(new Row
        {
            ["Id"] = "007",
            ["Username"] = "007",
        }));
        Assert.Equal("Cannot assign String to \"Id\"", ex.Message);
    }

    [Fact]
    public void AssignsLongCellOntoInt()
    {
        Assert.Equal(1, new MetaDataRowTypeConverter<Counted>().Convert(new Row { ["id"] = 1L }).id);
    }

    [Fact]
    public void AssignsLongCellOntoIntWhenShouldCoerceId()
    {
        var converter = new MetaDataRowTypeConverter<Counted> { ShouldCoerceId = true };
        Assert.Equal(1, converter.Convert(new Row { ["id"] = 1L }).id);
    }

    [Fact]
    public void ThrowsWhenGuidAssignedToString()
    {
        var id = System.Guid.Parse("54ef41f2-0cb4-4c72-97a7-776fd183f5ed");
        var ex = Assert.Throws<DatasourceException>(() =>
            new MetaDataRowTypeConverter<Keyed>().Convert(new Row { ["Uuid"] = new Value.Guid(id) }));
        Assert.Equal("Cannot assign Guid to \"Uuid\"", ex.Message);
    }

    [Fact]
    public void ThrowsWhenLongAssignedToString()
    {
        var ex = Assert.Throws<DatasourceException>(() =>
            new MetaDataRowTypeConverter<Keyed>().Convert(new Row { ["Uuid"] = 1L }));
        Assert.Equal("Cannot assign Int64 to \"Uuid\"", ex.Message);
    }

    sealed class FloorLong
    {
        public long? Floor { get; set; }
    }

    sealed class FloorUint
    {
        public uint? Floor { get; set; }
    }

    static Schema UnsignedFloor() => new(new Dictionary<string, SchemaColumn>
    {
        ["Floor"] = new("unsignedinteger", true),
    });

    [Fact]
    public void AssignsUnsignedIntegerCellOntoLong()
    {
        var converter = new MetaDataRowTypeConverter<FloorLong> { Schema = UnsignedFloor() };
        Assert.Equal(2L, converter.Convert(new Row { ["Floor"] = 2L }).Floor);
    }

    [Fact]
    public void AssignsUnsignedIntegerCellOntoUint()
    {
        var converter = new MetaDataRowTypeConverter<FloorUint> { Schema = UnsignedFloor() };
        Assert.Equal(2u, converter.Convert(new Row { ["Floor"] = 2L }).Floor);
    }

    public class Keyed
    {
        public string Uuid { get; set; } = "";
    }

    sealed class GuidKeyed
    {
        public Guid Uuid { get; set; }
    }

    sealed class TextToGuid : TypeConverter<Value, Value>
    {
        public override Value Convert(Value from) => from is Value.Text(var text)
            ? new Value.Guid(Guid.Parse(text))
            : throw new DatasourceException($"Cannot convert {from.GetType().Name} to Guid");
        public override Value ReverseConvert(Value to) => to;
    }

    [Fact]
    public void ConvertsStringOntoGuidProperty()
    {
        var id = Guid.Parse("54ef41f2-0cb4-4c72-97a7-776fd183f5ed");
        var converted = RowTypeConverter.From(
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
            {
                [(typeof(string), typeof(Guid))] = new TextToGuid(),
            },
            new Dictionary<string, string> { ["Uuid"] = "uuid" }).Convert(new Row { ["Uuid"] = id.ToString() });
        Assert.Equal(new Value.Guid(id), converted["Uuid"]);
        Assert.Equal(id, new MetaDataRowTypeConverter<GuidKeyed>().Convert(converted).Uuid);
    }

    [Fact]
    public void SkipsIndexersAndWriteOnlyProperties()
    {
        var mixed = new MetaDataRowTypeConverter<Mixed>().Convert(new Row { ["Label"] = "x", ["Count"] = 1L, ["Item"] = 2 });
        Assert.Equal("x", mixed.Label);
        Assert.Equal(1, mixed.Count);
        var obj = new MetaDataRowTypeConverter<WriteOnly>().Convert(new Row { ["Id"] = 1, ["missing"] = 2, ["Secret"] = 3 });
        Assert.Equal(1L, obj.Id);
    }

    sealed class OnlyOne : TypeConverter<Value, Value>
    {
        public override Value Convert(Value from) => from.ToObject() is long n && n == 1;
        public override Value ReverseConvert(Value to) => to;
    }

    [Fact]
    public void EmptyTextLeavesDictionaryAtDefault()
    {
        var item = new MetaDataRowTypeConverter<WithAttributes>().Convert(new Row
        {
            ["Id"] = 1L,
            ["Attributes"] = ""
        });
        Assert.Equal(1L, item.Id);
        Assert.Empty(item.Attributes);
    }

    [Fact]
    public void EmptyTextThrowsOnInteger()
    {
        var ex = Assert.Throws<DatasourceException>(() => new MetaDataRowTypeConverter<User>().Convert(new Row
        {
            ["Id"] = "",
            ["Username"] = "ada"
        }));
        Assert.Equal("Cannot assign String to \"Id\"", ex.Message);
    }

    [Fact]
    public void FieldOverrideBeatsTypeDefault()
    {
        var row = new Row
        {
            ["Id"] = 1,
            ["Username"] = "a",
            ["IsEnabled"] = 2,
            ["Created"] = new DateTime(2020, 1, 2, 0, 0, 0, DateTimeKind.Utc)
        };
        var converter = new MetaDataRowTypeConverter<User>(new Dictionary<string, TypeConverter<Value, Value>>
        {
            ["IsEnabled"] = new OnlyOne()
        });
        Assert.False(converter.Convert(row).IsEnabled);
    }

    [Fact]
    public void EmptyCatalogConvertReturnsSameRow()
    {
        var converter = RowTypeConverter.From(
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>(),
            new Dictionary<string, string> { ["name"] = "string" });
        var row = new Row { ["name"] = "ada" };
        Assert.Same(row, converter.Convert(row));
    }

    [Fact]
    public void FromUsesIntegerConverterForIntegerFamily()
    {
        var converter = RowTypeConverter.From(
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
            {
                [(typeof(long), typeof(uint))] = new OnlyOne(),
            },
            new Dictionary<string, string> { ["age"] = "unsignedinteger", ["name"] = "string" });
        Assert.Equal(new Value.Bool(true), converter.Convert(new Row { ["age"] = 1L, ["name"] = "a" })["age"]);
        Assert.Equal(new Value.Text("a"), converter.Convert(new Row { ["age"] = 1L, ["name"] = "a" })["name"]);
    }

    sealed class BoolToLong : TypeConverter<Value, Value>
    {
        public override Value Convert(Value from) => from is Value.Bool(var flag)
            ? flag ? 1L : 0L
            : throw new DatasourceException($"Cannot convert {from.GetType().Name} to long");
        public override Value ReverseConvert(Value to) => to;
    }

    sealed class TextToStamp : TypeConverter<Value, Value>
    {
        public override Value Convert(Value from) => from is Value.Text(var text)
            ? new Value.DateTime(DateTime.Parse(text, null, System.Globalization.DateTimeStyles.RoundtripKind))
            : throw new DatasourceException($"Cannot convert {from.GetType().Name} to DateTime");
        public override Value ReverseConvert(Value to) => to;
    }

    [Fact]
    public void ConvertsJoinAliasUsingPropertyDestination()
    {
        var converter = RowTypeConverter.From(
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
            {
                [(typeof(string), typeof(DateTime))] = new TextToStamp(),
            },
            new Dictionary<string, string> { ["created"] = "datetime" });
        var stamp = new DateTime(2020, 1, 2, 3, 4, 5, DateTimeKind.Utc);
        var converted = converter.Convert(new Row
        {
            ["created"] = "2020-01-02T03:04:05.0000000Z",
            ["Addresscreated"] = "2020-01-02T03:04:05.0000000Z",
            ["contactId"] = "1",
        });
        Assert.Equal(new Value.DateTime(stamp), converted["created"]);
        Assert.Equal(new Value.DateTime(stamp), converted["Addresscreated"]);
        Assert.Equal(new Value.Text("1"), converted["contactId"]);
    }

    [Fact]
    public void ReverseConvertUsesUniqueCatalogDestination()
    {
        var converter = RowTypeConverter.From(
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
            {
                [(typeof(bool), typeof(long))] = new BoolToLong(),
                [(typeof(long), typeof(bool))] = new OnlyOne(),
            },
            new Dictionary<string, string> { ["flag"] = "bool" });
        Assert.Equal(new Value.Int(1), converter.ReverseConvert(new Row { ["flag"] = true })["flag"]);
    }

    [Fact]
    public void ReverseConvertStaysIdentityWhenCatalogHasSeveralDestinations()
    {
        var converter = RowTypeConverter.From(
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
            {
                [(typeof(bool), typeof(long))] = new BoolToLong(),
                [(typeof(bool), typeof(string))] = new BoolToLong(),
            },
            new Dictionary<string, string> { ["flag"] = "bool" });
        Assert.Equal(new Value.Bool(true), converter.ReverseConvert(new Row { ["flag"] = true })["flag"]);
    }

    [Fact]
    public void AppliesFieldOverrideOnDictionaryRows()
    {
        var converter = new MetaDataRowTypeConverter<Dictionary<string, Value>>(new Dictionary<string, TypeConverter<Value, Value>>
        {
            ["flag"] = new OnlyOne()
        });
        var dest = converter.Convert(new Row { ["flag"] = 1L, ["name"] = "a" });
        Assert.Equal(new Value.Bool(true), dest["flag"]);
        Assert.Equal(new Value.Text("a"), dest["name"]);
        Assert.Equal(new Value.Bool(true), converter.ReverseConvert(dest)["flag"]);
    }
}
