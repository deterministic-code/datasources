using System.Collections.Generic;
using System.Threading.Tasks;
using Datasources;
using static Datasources.Cmp;
using Backend.Types.Datasource;
using Backend.Types.View;

public class UsersService
{
    private readonly ICRUDRepository<UserBase> repository;

    public UsersService(ICRUDRepository<UserBase> repository)
    {
        this.repository = repository;
    }
    public async Task<UserBase> Create(UserBaseCreate input)
    {
        var item = new UserBase { Username = input.Username, Password = input.Password, IsEnabled = input.IsEnabled };
        return await repository.Create(item);
    }
    public async Task<IReadOnlyList<UserBase>> GetByUsername(string Username)
    {
        var query = new SelectStatement(new()
        {
            Table = "UserBase",
            Fields = ["Id", "Uuid", "Created", "Updated", "Username", "Password", "IsEnabled"],
            Where = new Where("Username", eq, Datasources.Value.From(Username)),
        });
        var rows = new List<UserBase>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<UserBase?> GetSingleByUuid(Guid Uuid)
    {
        var query = new SelectStatement(new()
        {
            Table = "UserBase",
            Fields = ["Id", "Uuid", "Created", "Updated", "Username", "Password", "IsEnabled"],
            Where = new Where("Uuid", eq, Datasources.Value.From(Uuid)),
            Limit = 1,
        });
        return await repository.ReadSingle(query);
    }
    public async Task<IReadOnlyList<UserBase>> GetByIsEnabled(bool IsEnabled)
    {
        var query = new SelectStatement(new()
        {
            Table = "UserBase",
            Fields = ["Id", "Uuid", "Created", "Updated", "Username", "Password", "IsEnabled"],
            Where = new Where("IsEnabled", eq, Datasources.Value.From(IsEnabled)),
        });
        var rows = new List<UserBase>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<UserBase>> GetByGreaterThanId(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "UserBase",
            Fields = ["Id", "Uuid", "Created", "Updated", "Username", "Password", "IsEnabled"],
            Where = new Where("Id", gt, Datasources.Value.From(Id)),
        });
        var rows = new List<UserBase>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<string>> GetUsernameById(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "UserBase",
            Fields = ["Username"],
            Where = new Where("Id", eq, Datasources.Value.From(Id)),
        });
        var rows = new List<string>();
        await foreach (var row in repository.Read(query))
            rows.Add(row.Username);
        return rows;
    }
    public async Task<long> GetCountByGreaterThanId(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "UserBase",
            Fields = [Aggregate.Count("*")],
            Where = new Where("Id", gt, Datasources.Value.From(Id)),
            Limit = 1,
        });
        await foreach (var row in repository.Read(query)) { }
        return default;
    }
    public async Task<Response> UpdateBy(UserBase item)
    {
        return await repository.Update(item);
    }
    public async Task<Response> DeleteByUsername(string Username)
    {
        var statement = new DeleteStatement("UserBase", new Where("Username", eq, Datasources.Value.From(Username)));
        var item = new UserBase();
        return await repository.Delete(item, statement.Where);
    }
}
