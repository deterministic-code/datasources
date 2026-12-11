# Statement validator

Paste SQL. The page calls `StatementParser.parse` and `DefaultStatementTextRenderer`. A valid statement is one the parser accepts and whose rendered SQL matches the input. The tree is that statement. Every dialect renders the same tree.

<StatementValidator />
