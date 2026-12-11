namespace Datasources;

public sealed record CRUDWriteOptions
{
    public bool RequireOneRow { get; init; }
}
