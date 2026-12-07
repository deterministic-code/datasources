// schema-version: 1.0
namespace Backend.Types.View;

/** View UserBaseCreate. */
public class UserBaseCreate
{
    public string Username { get; set; } = "";
    public string Password { get; set; } = "";
    public bool IsEnabled { get; set; } = true;
}
