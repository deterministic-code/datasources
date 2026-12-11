namespace Datasources;

public interface ICRUDRepository<T> : IReadonlyRepository<T>
{
    IReadOnlyList<string> Ids { get; }
    Task<T> Create(T item);
    Task<Response> Update(T item, IWhere? byWhere = null, CRUDWriteOptions? options = null);
    Task<Response> Delete(T item, IWhere? byWhere = null, CRUDWriteOptions? options = null);
    Task<T?> ReadSingleById(Value id);
    Task<T?> ReadSingleById(Row ids);
}
