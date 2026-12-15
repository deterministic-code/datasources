#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NestedSelectRelationKind {
    Object,
    List,
    Dictionary,
}
