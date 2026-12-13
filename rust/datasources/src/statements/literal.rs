use crate::value::Value;

#[derive(Clone)]
pub struct Literal {
    pub value: Value,
    pub inline: bool,
}

impl Literal {
    pub fn new(value: impl Into<Value>) -> Self {
        Self {
            value: value.into(),
            inline: false,
        }
    }

    pub fn inline(value: impl Into<Value>) -> Self {
        Self {
            value: value.into(),
            inline: true,
        }
    }
}
