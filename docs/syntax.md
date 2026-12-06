# Syntax Decision
program     = statement* ;

statement   = declaration
            | shout_stmt ;

declaration = "let" IDENTIFIER "=" expression ";" ;

shout_stmt  = "shout" "(" expression ")" ";" ;

expression  = term (("+" | "-") term)* ;

term        = unary (("*" | "/") unary)* ;

unary       = "-" unary
            | primary ;

primary     = NUMBER
            | IDENTIFIER
            | "(" expression ")" ;