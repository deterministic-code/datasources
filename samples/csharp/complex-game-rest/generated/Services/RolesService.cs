using System.Collections.Generic;
using System.Threading.Tasks;
using Datasources;
using static Datasources.Cmp;
using Backend.Types.Datasource;
using Backend.Types.View;

public class RolesService
{
    private readonly ICRUDRepository<Role> repository;

    public RolesService(ICRUDRepository<Role> repository)
    {
        this.repository = repository;
    }
    public async Task<Role> Create(RoleCreate input)
    {
        var item = new Role { Name = input.Name, Description = input.Description, IsEnabled = input.IsEnabled };
        return await repository.Create(item);
    }
    public async Task<IReadOnlyList<Role>> GetByName(string Name)
    {
        var query = new SelectStatement(new()
        {
            Table = "Role",
            Fields = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description", "IsEnabled"],
            Where = new Where("Name", eq, Datasources.Value.From(Name)),
        });
        var rows = new List<Role>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<Role?> GetSingleByUuid(Guid Uuid)
    {
        var query = new SelectStatement(new()
        {
            Table = "Role",
            Fields = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description", "IsEnabled"],
            Where = new Where("Uuid", eq, Datasources.Value.From(Uuid)),
            Limit = 1,
        });
        return await repository.ReadSingle(query);
    }
    public async Task<IReadOnlyList<Role>> GetByIsEnabled(bool IsEnabled)
    {
        var query = new SelectStatement(new()
        {
            Table = "Role",
            Fields = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description", "IsEnabled"],
            Where = new Where("IsEnabled", eq, Datasources.Value.From(IsEnabled)),
        });
        var rows = new List<Role>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<Role>> GetByGreaterThanId(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "Role",
            Fields = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description", "IsEnabled"],
            Where = new Where("Id", gt, Datasources.Value.From(Id)),
        });
        var rows = new List<Role>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<string>> GetNameById(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "Role",
            Fields = ["Name"],
            Where = new Where("Id", eq, Datasources.Value.From(Id)),
        });
        var rows = new List<string>();
        await foreach (var row in repository.Read(query))
            rows.Add(row.Name);
        return rows;
    }
    public async Task<long> GetCountByGreaterThanId(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "Role",
            Fields = [Aggregate.Count("*")],
            Where = new Where("Id", gt, Datasources.Value.From(Id)),
            Limit = 1,
        });
        await foreach (var row in repository.Read(query)) { }
        return default;
    }
    public async Task<Response> UpdateBy(Role item)
    {
        var expected = item.Version;
        var response = await repository.Update(item, new Where("Id", eq, Datasources.Value.From(item.Id)).And("Version", eq, Datasources.Value.From(expected)));
        return response.RowsAffected == 1 ? response : throw new DatasourceException($"Update affected {response.RowsAffected} rows");
    }
    public async Task<Response> DeleteByName(string Name)
    {
        var statement = new DeleteStatement("Role", new Where("Name", eq, Datasources.Value.From(Name)));
        var item = new Role();
        return await repository.Delete(item, statement.Where);
    }
}
