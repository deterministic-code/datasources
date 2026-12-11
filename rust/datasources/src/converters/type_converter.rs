use crate::result::Result;

pub trait TypeConverter<To, From> {
    fn convert(&self, from: &From) -> Result<To>;
    fn reverse_convert(&self, to: &To) -> Result<From>;

    /// `convert` for a caller that is finished with `from`, so it can be changed in place.
    fn convert_owned(&self, from: From) -> Result<To> {
        self.convert(&from)
    }
}
