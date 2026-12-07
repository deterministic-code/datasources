using System.Collections.Generic;
using System.Threading.Tasks;
using Datasources;
using static Datasources.Cmp;
using Backend.Types.Datasource;
using Backend.Types.View;

public class NodesService
{
    private readonly ICRUDRepository<Node> repository;

    public NodesService(ICRUDRepository<Node> repository)
    {
        this.repository = repository;
    }
    public async Task<Node> Create(NodeCreate input)
    {
        var item = new Node { Value = input.Value };
        return await repository.Create(item);
    }
    public async Task<IReadOnlyList<Node>> GetByValue(string Value)
    {
        var query = new SelectStatement(new()
        {
            Table = "Node",
            Fields = ["Id", "Value"],
            Where = new Where("Value", eq, Datasources.Value.From(Value)),
        });
        var rows = new List<Node>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<Node>> GetByGreaterThanId(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "Node",
            Fields = ["Id", "Value"],
            Where = new Where("Id", gt, Datasources.Value.From(Id)),
        });
        var rows = new List<Node>();
        await foreach (var row in repository.Read(query))
            rows.Add(row);
        return rows;
    }
    public async Task<IReadOnlyList<string>> GetValueById(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "Node",
            Fields = ["Value"],
            Where = new Where("Id", eq, Datasources.Value.From(Id)),
        });
        var rows = new List<string>();
        await foreach (var row in repository.Read(query))
            rows.Add(row.Value);
        return rows;
    }
    public async Task<long> GetCountByGreaterThanId(long Id)
    {
        var query = new SelectStatement(new()
        {
            Table = "Node",
            Fields = [Aggregate.Count("*")],
            Where = new Where("Id", gt, Datasources.Value.From(Id)),
            Limit = 1,
        });
        await foreach (var row in repository.Read(query)) { }
        return default;
    }
    public async Task<Response> UpdateBy(Node item)
    {
        return await repository.Update(item);
    }
    public async Task<Response> DeleteByValue(string Value)
    {
        var statement = new DeleteStatement("Node", new Where("Value", eq, Datasources.Value.From(Value)));
        var item = new Node();
        return await repository.Delete(item, statement.Where);
    }
}
