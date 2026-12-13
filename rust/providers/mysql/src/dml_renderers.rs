use crate::MysqlDriver;
use datasources::{ConditionRenderer, ConditionVisitor, ExpressionRenderer};

pub struct MysqlExpressionRenderer;

impl MysqlExpressionRenderer {
    pub fn new() -> ExpressionRenderer {
        ExpressionRenderer::new(MysqlDriver::quote, MysqlDriver::parameter)
    }
}

pub fn mysql_condition_renderer() -> Box<dyn ConditionVisitor> {
    Box::new(ConditionRenderer::new(MysqlExpressionRenderer::new()))
}
