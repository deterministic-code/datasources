// schema-version: 1.0
namespace Backend.Types.View;

/** View RoleCreate. */
public class RoleCreate
{
    public string Name { get; set; } = "";
    public string Description { get; set; } = "";
    public bool IsEnabled { get; set; } = true;
}
