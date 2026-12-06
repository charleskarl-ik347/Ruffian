
# Decision Log
In this document, there will be a lot of test cases and all of the other stuff that might affect the coding progress.
## V0.0.3
**Date: November 30, 2026**
### LEX-001: Source Position Tracking
Every token contains its token kind, line number, and column number.
Source positions use one-based indexing and refer to the beginning of each token.
### LEX-002: Comment Recognition
The lexer recognizes double forward slashes (//) as single-line comments.
Lexical lookahead distinguishes division operators from comments. Comments are excluded from the resulting token stream.
### LEX-003: Negative Numbers
Negative numbers are represented by separate minus and number tokens.
Unary negation will be handled by the parser rather than the lexer.
### LEX-004: Separation of Responsibilities
The lexer is responsible for token recognition and lexical diagnostics.
Operator precedence, expression structure, variable scope, and evaluation are delegated to subsequent components.
### LEX-005: Testing Methodology
Lexer validation includes individual token tests, edge cases, source position tests, error handling, and complete program integration tests. 

