using System.Collections.Generic;
using System.Threading.Tasks;
using Datasources;
using static Datasources.Cmp;
using Backend.Types.View;

public class LegacyContactsService
{
    private readonly ICRUDRepository<LegacyContact> repository;

    public LegacyContactsService(ICRUDRepository<LegacyContact> repository)
    {
        this.repository = repository;
    }
    public async Task<IReadOnlyList<LegacyContact>> GetByEmail(string Email)
    {
        var query = new SelectStatement(new()
        {
            Table = "LegacyContact",
            Fields = ["Key", "FirstName", "LastName", "Email", "ImportedAt"],
            Where = new Where("Email", eq, Datasources.Value.From(Email)),
        });
        var rows = new List<LegacyContact>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<LegacyContact>> GetByFirstNameAndLastName(string FirstName, string LastName)
    {
        var query = new SelectStatement(new()
        {
            Table = "LegacyContact",
            Fields = ["Key", "FirstName", "LastName", "Email", "ImportedAt"],
            Where = new Where("FirstName", eq, Datasources.Value.From(FirstName)).And("LastName", eq, Datasources.Value.From(LastName)),
        });
        var rows = new List<LegacyContact>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<Response> UpdateSetFirstNameByEmail(string FirstName, string Email)
    {
        var statement = new UpdateStatement("LegacyContact", [new Parameter("FirstName", Datasources.Value.From(FirstName))], new Where("Email", eq, Datasources.Value.From(Email)));
        var item = await repository.ReadSingle(new Where("Email", eq, Datasources.Value.From(Email))) ?? new LegacyContact();
        item.FirstName = FirstName;
        return await repository.Update(item, new Where("Email", eq, Datasources.Value.From(Email)));
    }
    public async Task<Response> DeleteByEmail(string Email)
    {
        var statement = new DeleteStatement("LegacyContact", new Where("Email", eq, Datasources.Value.From(Email)));
        var item = new LegacyContact();
        return await repository.Delete(item, statement.Where);
    }
}
