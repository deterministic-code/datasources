#[derive(Clone, Copy, Debug, Default)]
pub struct CRUDWriteOptions {
    pub require_one_row: bool,
}

impl CRUDWriteOptions {
    pub fn require_one_row() -> Self {
        Self {
            require_one_row: true,
        }
    }
}
