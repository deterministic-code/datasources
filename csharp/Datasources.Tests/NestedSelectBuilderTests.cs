using Datasources.Tests.Contact;

namespace Datasources.Tests;

public class NestedSelectBuilderTests
{
    [Fact]
    public void BuildsContactJoinsAndMap()
    {
        var nested = ContactReads.All();
        Assert.Equal("Contact", nested.Select.Table);
        Assert.Equal(
            [
                "Contact.Id",
                "Contact.FirstName",
                "Contact.LastName",
                "Contact.Email",
                "Contact.ContactSource.Id",
                "Contact.ContactSource.Name",
                "Contact.ContactType.Id",
                "Contact.ContactType.Name",
                "Contact.Address.Id",
                "Contact.Address.Line1",
                "Contact.Address.City",
                "Contact.Address.AddressType.Id",
                "Contact.Address.AddressType.Name",
                "Contact.Phone.Id",
                "Contact.Phone.Number",
                "Contact.Phone.PhoneType.Id",
                "Contact.Phone.PhoneType.Name",
            ],
            nested.Select.Fields);
        Assert.Equal(6, nested.Select.Joins.Count);
        Assert.Equal("ContactSource", nested.Select.Joins[0].Table);
        Assert.Equal("PhoneType", nested.Select.Joins[5].Table);
        Assert.Equal("Id", nested.Map.Key);
        Assert.Contains("FirstName", nested.Map.Fields.Keys);
        Assert.True(nested.Map.Fields["Addresses"] is TypeMapField.Group group && group.Map.Key == "AddressId");
        Assert.True(nested.Map.Fields["Addresses"] is TypeMapField.Group addresses
            && addresses.Map.Fields["Id"] is TypeMapField.Column { Source: "AddressId" }
            && !addresses.Map.Fields.ContainsKey("AddressId"));
        Assert.True(nested.Map.Fields["Phones"] is TypeMapField.Group phones && phones.Map.Key == "PhoneId");
    }

    [Fact]
    public void StopAtDropsPhones()
    {
        var nested = new NestedSelectBuilder().Build(ContactReads.ContactGraph(), new NestedSelectBuilderOptions { StopAt = ["Phones"] });
        Assert.DoesNotContain(nested.Select.Fields, field => field.Contains("Phone", StringComparison.Ordinal));
        Assert.DoesNotContain(nested.Select.Joins, join => join.Table.Contains("Phone", StringComparison.Ordinal));
        Assert.False(nested.Map.Fields.ContainsKey("Phones"));
        Assert.True(nested.Map.Fields.ContainsKey("Addresses"));
    }

    [Fact]
    public void ProcedureAddsWhereArgument()
    {
        var procedure = ContactReads.WithoutPhones("varchar");
        Assert.Equal("ReadContactsByEmail", procedure.Name);
        Assert.Equal("Contact.Email", Assert.Single(procedure.Arguments).Path);
        Assert.Contains("Contact.Email", DefaultStatementTextRenderer.Instance.Render(procedure.Select));
        Assert.DoesNotContain("Phone", DefaultStatementTextRenderer.Instance.Render(procedure.Select), StringComparison.Ordinal);
        Assert.Equal("", DefaultStatementTextRenderer.Instance.Render(procedure));
    }

    [Fact]
    public void ProcedureAndsOntoExistingWhere()
    {
        var nested = new NestedSelectBuilder().Build(
            ContactReads.ContactGraph(),
            new NestedSelectBuilderOptions
            {
                StopAt = ["Phones"],
                Where = new Where(new Operator.Equals("Contact.Id", 1)),
            });
        var procedure = new CreateNestedReadStoredProcedureStatement(
            "ReadContactsByEmail",
            nested,
            [new NestedWhereArgument("Contact.Email", new RoutineParameter("email", "varchar"))]);
        Assert.Contains(" AND ", DefaultStatementTextRenderer.Instance.Render(procedure.Select));
    }

    [Fact]
    public void MapsDictionaryRelationOntoKeyAndValueAliases()
    {
        var nested = new NestedSelectBuilder().Build(new NestedSelectType
        {
            Name = "Contact",
            Key = "Id",
            Properties = ["Id"],
            Relations =
            [
                new NestedSelectRelation
                {
                    Name = "Settings",
                    Kind = NestedSelectRelationKind.Dictionary,
                    From = "Id",
                    To = "ContactId",
                    Target = new NestedSelectType
                    {
                        Name = "Setting",
                        Key = "key",
                        Properties = ["key", "value"],
                    },
                },
            ],
        });
        Assert.True(nested.Map.Fields["Settings"] is TypeMapField.Dictionary { Key: "key", Value: "value" });
    }

    [Fact]
    public async Task ListGroupKeyIsOwnerPlusPropertyWhenIdCollides()
    {
        var nested = new NestedSelectBuilder().Build(new NestedSelectType
        {
            Name = "Contact",
            Key = "id",
            Properties = ["id", "firstName"],
            Relations =
            [
                new NestedSelectRelation
                {
                    Name = "addresses",
                    Kind = NestedSelectRelationKind.List,
                    From = "id",
                    To = "contactId",
                    Target = new NestedSelectType
                    {
                        Name = "Address",
                        Key = "id",
                        Properties = ["id", "contactId", "line1"],
                    },
                },
            ],
        });
        var group = Assert.IsType<TypeMapField.Group>(nested.Map.Fields["addresses"]);
        Assert.Equal("Addressid", group.Map.Key);
        Assert.Equal("Addressid", Assert.IsType<TypeMapField.Column>(group.Map.Fields["id"]).Source);
        var mapped = new FlatToNestedMapper(nested.Map).Map(
        [
            new Row
            {
                ["id"] = 1,
                ["firstName"] = "First1",
                ["Addressid"] = 10,
                ["contactId"] = 1,
                ["line1"] = "1 Main",
            },
        ]);
        var addresses = Assert.IsType<MappedValue.Many>(Assert.Single(mapped)["addresses"]);
        Assert.Equal(10L, Assert.IsType<MappedValue.Cell>(Assert.Single(addresses.Items)["id"]).Value.ToObject());
        IList<ListContact> parents = [];
        await new NestedToObjectEnrichmentStrategy<ListContact>(nested.Map).Apply<ListAddress>(
            null!,
            new Enrichment("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            parents,
            [
                new Row
                {
                    ["id"] = 1,
                    ["firstName"] = "First1",
                    ["Addressid"] = 10,
                    ["contactId"] = 1,
                    ["line1"] = "1 Main",
                },
            ]);
        Assert.Equal(10, Assert.Single(parents).addresses[0].id);
    }

    sealed class ListContact
    {
        public long id { get; set; }
        public string firstName { get; set; } = "";
        public List<ListAddress> addresses { get; set; } = [];
    }

    sealed class ListAddress
    {
        public long id { get; set; }
        public long contactId { get; set; }
        public string line1 { get; set; } = "";
    }
}
