# Athena Grammar (`EBNF.md`) — for SPEC v1.7

This document gives the complete grammar of Athena v1.7: the lexical rules (Section 1), the indentation algorithm (Section 2), and the syntax (Sections 3 to 8). It is the reference for the hand-written lexer and the recursive-descent + Pratt parser described in SPEC Section 17.

The grammar describes what **parses**. Many programs it accepts are still rejected later, by name resolution or type checking (for example `try` outside its allowed positions, a `let` argument without marker, a shadowed name). Those rules live in `SPEC.md`; Section 9 lists the ones the parser must not try to enforce.

## Notation

| Notation | Meaning |
| :--- | :--- |
| `a ::= b` | `a` is defined as `b` |
| `"x"` | the literal token or character sequence `x` |
| `a b` | `a` followed by `b` |
| `a \| b` | `a` or `b` |
| `[ a ]` | optional `a` |
| `{ a }` | zero or more `a` |
| `( a )` | grouping |
| `'a'..'z'` | a character in a range |
| `UPPER` | a token produced by the lexer |
| `(* … *)` | comment |

`list(x)` is shorthand for `x { "," x } [ "," ]`: a non-empty comma-separated list with an optional trailing comma. Trailing commas are allowed in every comma-separated list of the language.

---

## 1. Lexical Grammar

### 1.1 Source Text

A source file is UTF-8. A byte order mark at the start is ignored. Line terminators are `LF` or `CR LF`; a lone `CR` is a lexical error.

### 1.2 Whitespace and Comments

```ebnf
SPACE        ::= " "
TAB          ::= "\t"
LINE_COMMENT ::= "//" { any character except line terminator }      (* not "///" at line start, see DOC_COMMENT *)
BLOCK_COMMENT::= "/*" { any character } "*/"                          (* not nested *)
DOC_COMMENT  ::= "///" { any character except line terminator }      (* only as the first token of a line *)
```

- Spaces separate tokens. A tab is allowed between tokens, but a tab in the **leading indentation** of a line is a lexical error (SPEC Section 0).
- A block comment does not nest: the first `*/` ends it. An unterminated block comment is a lexical error.
- A line whose first token is `///` produces a `DOC_COMMENT` token carrying the text after `///` (one leading space removed if present). `////` and more slashes form an ordinary line comment. A `///` that is not the first token of its line is an ordinary line comment.

### 1.3 Identifiers and Keywords

```ebnf
IDENT_START  ::= 'a'..'z' | 'A'..'Z' | "_"
IDENT_CHAR   ::= IDENT_START | '0'..'9'
WORD         ::= IDENT_START { IDENT_CHAR }
```

A `WORD` is a `KEYWORD` if it is one of the 49 hard keywords of SPEC Section 0, `RESERVED` if it is `unsafe`, the wildcard token `"_"` if it is exactly `_`, and an `IDENT` otherwise.

```text
KEYWORD ::= if elif else while for in break continue return match pass
            try catch defer errdefer
            async await yield spawn
            comptime const let def fn attr class struct enum trait impl type import from as
            true false and or not is
            self Self super
            int float bool str char void
```

`RESERVED` and keywords can never be identifiers. The word `weak` is **contextual**: it is an ordinary identifier everywhere except inside the capture list of a lambda (Section 6.10).

### 1.4 Numeric Literals

```ebnf
DEC_DIGIT    ::= '0'..'9'
HEX_DIGIT    ::= DEC_DIGIT | 'a'..'f' | 'A'..'F'
DEC_DIGITS   ::= DEC_DIGIT { DEC_DIGIT | "_" }
INT_LITERAL  ::= DEC_DIGITS
               | "0x" HEX_DIGIT { HEX_DIGIT | "_" }
               | "0b" ( "0" | "1" ) { "0" | "1" | "_" }
               | "0o" '0'..'7' { '0'..'7' | "_" }
FLOAT_LITERAL::= DEC_DIGITS "." DEC_DIGITS [ EXPONENT ]
               | DEC_DIGITS EXPONENT
EXPONENT     ::= ( "e" | "E" ) [ "+" | "-" ] DEC_DIGITS
```

- A literal cannot end with `_`, and `_` cannot follow a prefix directly (`0x_FF` is an error).
- A float literal needs digits on both sides of `.`: `1.` and `.5` are errors. `1..5` lexes as `INT_LITERAL ".." INT_LITERAL`.
- `1.5.sqrt()` lexes as `FLOAT_LITERAL "." IDENT ...`; `3.max(4)` lexes as `INT_LITERAL "." IDENT ...` because a `.` followed by a letter never starts a fraction.
- An integer literal whose value exceeds `int.MAX` is an error, even after a unary `-` (SPEC Section 0).

### 1.5 Character Literals

```ebnf
CHAR_LITERAL ::= "'" ( CHAR_CHAR | ESCAPE ) "'"
CHAR_CHAR    ::= any Unicode scalar except "'", "\", line terminator
ESCAPE       ::= "\n" | "\t" | "\r" | "\\" | "\"" | "\'" | "\0"
               | "\u{" HEX_DIGIT { HEX_DIGIT } "}"          (* 1 to 6 digits, a valid scalar value *)
```

### 1.6 String Literals

```ebnf
STRING       ::= "\"" { STR_CHAR | ESCAPE } "\""
RAW_STRING   ::= "r\"" { any character except "\"" and line terminator } "\""
FSTRING      ::= "f\"" { STR_CHAR | ESCAPE | "{{" | "}}" | INTERPOLATION } "\""
ML_STRING    ::= "\"\"\"" { any character | ESCAPE } "\"\"\""       (* escapes processed *)
ML_RAW       ::= "r\"\"\"" { any character } "\"\"\""               (* no escapes *)
ML_FSTRING   ::= "f\"\"\"" { any character | ESCAPE | "{{" | "}}" | INTERPOLATION } "\"\"\""
STR_CHAR     ::= any Unicode scalar except "\"", "\", line terminator
INTERPOLATION::= "{" FEXPR "}"
```

- `FEXPR` is an expression (Section 6) lexed recursively, with these restrictions: it cannot contain `"`, `\`, a comment, a line terminator in single-line f-strings, or another f-string. A `}` that closes the interpolation is the first `}` not matched by a `{` inside `FEXPR`.
- `{{` and `}}` produce literal braces. A lone `}` in the literal part is an error.
- Multiline strings end at the first `"""`. They are normalized after lexing and **before** interpolation (SPEC Section 0): leading newline removed, closing-line whitespace removed, common indentation removed. Tabs in the content are kept and never count as indentation.
- Non-raw strings may not contain an unknown escape (`"\q"` is an error).

### 1.7 Operators and Delimiters

The lexer always takes the longest match:

```text
Delimiters:  (  )  [  ]  {  }  ,  :  .  @  ->
Ranges:      ..  ..=
Arithmetic:  +  -  *  /  %
Bitwise:     &  |  ^  ~  <<  >>
Comparison:  ==  !=  <  <=  >  >=
Assignment:  =  +=  -=  *=  /=  %=  &=  |=  ^=  <<=  >>=
Cast:        as?        (* the keyword "as" immediately followed by "?" with no space *)
```

`;` and `\` outside strings, characters, and comments are lexical errors (SPEC Section 0: one statement per line, no line continuation). `?` is valid only as part of `as?`.

---

## 2. Logical Lines and Indentation

The lexer turns physical lines into **logical lines** and emits `NEWLINE`, `INDENT`, and `DEDENT` tokens.

### 2.1 Bracket Depth

The lexer counts open `(`, `[`, and `{`. While the depth is greater than zero, line terminators and indentation are ignored: a logical line can span several physical lines inside brackets. Interpolations inside f-strings follow the same rule within their own braces. A closing bracket that does not match the innermost open bracket is an error.

### 2.2 Blank and Comment Lines

A line containing only spaces, tabs after the indentation, and comments produces no token and does not affect indentation, **except** a `DOC_COMMENT` line, which produces `DOC_COMMENT NEWLINE` and must be indented like the declaration that follows it.

### 2.3 Indentation Algorithm

The lexer keeps a stack of indentation widths, initially `[0]`. At the start of each logical line (bracket depth zero), it measures the number of leading spaces `w`:

1. If `w` equals the top of the stack, no token is emitted.
2. If `w` is greater, it pushes `w` and emits `INDENT`. This is valid only if the previous logical line ended with `:` (a block opener); otherwise it is an "unexpected indent" error.
3. If `w` is smaller, it pops widths, emitting one `DEDENT` per pop, until the top equals `w`. If no width on the stack equals `w`, it is an "inconsistent dedent" error.

At the end of the file, the lexer emits `NEWLINE` if the last logical line had none, then one `DEDENT` per width above `0`.

A line that ends with `:` (outside brackets) must be followed by an `INDENT`. The only exception is a bodyless declaration, which never ends with `:` (SPEC Section 6).

---

## 3. Modules and Declarations

```ebnf
module          ::= { NEWLINE | top_item } EOF

top_item        ::= { DOC_COMMENT NEWLINE } { decorator NEWLINE } top_decl

decorator       ::= "@" qualified_name [ "(" [ list(decorator_arg) ] ")" ]
decorator_arg   ::= expr
                  | IDENT "=" expr

top_decl        ::= import_decl
                  | from_import_decl
                  | function_decl
                  | class_decl
                  | struct_decl
                  | enum_decl
                  | trait_decl
                  | type_alias
                  | comptime_decl
                  | module_let
                  | extern_const

import_decl     ::= "import" module_path [ "as" IDENT ] NEWLINE
from_import_decl::= "from" module_path "import" import_items NEWLINE
import_items    ::= list(import_item)
                  | "(" list(import_item) ")"
import_item     ::= IDENT [ "as" IDENT ]
module_path     ::= IDENT { "." IDENT }

type_alias      ::= "type" IDENT "=" type NEWLINE
comptime_decl   ::= "comptime" IDENT [ ":" type ] "=" expr NEWLINE
module_let      ::= "let" IDENT [ ":" type ] "=" expr NEWLINE
extern_const    ::= "const" IDENT ":" type NEWLINE              (* valid only under @extern *)

qualified_name  ::= IDENT { "." IDENT }
```

- `@public(get)` is the decorator `public` with the single argument `get`; the parser treats `get` as an expression (an identifier) and the resolver recognizes it.
- A decorator line contains exactly one decorator (SPEC Section 0); `@a @b` on one line is a syntax error.
- `@public` before `from … import …` makes it a re-export.

---

## 4. Functions, Classes, Structs, Enums, Traits

### 4.1 Functions

```ebnf
function_decl   ::= [ "async" ] "def" IDENT [ generic_params ] "(" [ param_list ] ")"
                    [ "->" type ] function_tail
function_tail   ::= ":" block                                     (* with body *)
                  | NEWLINE                                       (* bodyless *)

param_list      ::= self_param [ "," list(param) ]
                  | list(param)
                  | self_param ","
self_param      ::= [ "let" ] "self"
param           ::= [ "let" ] IDENT ":" type [ "=" expr ]
```

A bodyless function is valid only when `@abstract`, `@extern`, inside a trait, or inside an `@extern class` (checked after parsing).

### 4.2 Generic Parameters

```ebnf
generic_params  ::= "[" list(generic_param) "]"
generic_param   ::= IDENT [ ":" bound_list ]
                  | "comptime" IDENT ":" type
bound_list      ::= type { "+" type }
```

### 4.3 Classes and Structs

```ebnf
class_decl      ::= "class" IDENT [ generic_params ] [ "(" type ")" ] ":" type_body
struct_decl     ::= "struct" IDENT [ generic_params ] ":" type_body

type_body       ::= NEWLINE INDENT { member } DEDENT
member          ::= { DOC_COMMENT NEWLINE } { decorator NEWLINE } member_decl
                  | "pass" NEWLINE
member_decl     ::= attr_decl
                  | function_decl
                  | impl_block
attr_decl       ::= "attr" IDENT ":" type [ "=" expr ] NEWLINE
impl_block      ::= "impl" type ":" NEWLINE INDENT { member } DEDENT
```

### 4.4 Enums

```ebnf
enum_decl       ::= "enum" IDENT [ generic_params ] ":" enum_body
enum_body       ::= NEWLINE INDENT { enum_item } DEDENT
enum_item       ::= { DOC_COMMENT NEWLINE } { decorator NEWLINE } ( variant | member_decl )
                  | "pass" NEWLINE
variant         ::= IDENT [ "(" list(variant_field) ")" ] "=" expr NEWLINE
variant_field   ::= IDENT ":" type
```

Every variant has a discriminant (SPEC Section 9), so `"=" expr` is mandatory in the grammar. A line starting with an `IDENT` inside an enum body is a variant; members start with `attr`, `def`, `async`, `impl`, or a decorator.

### 4.5 Traits

```ebnf
trait_decl      ::= "trait" IDENT [ generic_params ] trait_header_end type_body
trait_header_end::= ":"                                           (* followed by NEWLINE INDENT *)
                  | ":" bound_list ":"                            (* supertraits *)
```

After the trait name and generic parameters, a `:` followed by `NEWLINE` opens the body; a `:` followed by anything else starts the supertrait list, which ends with a second `:`.

---

## 5. Statements

```ebnf
block           ::= NEWLINE INDENT statement { statement } DEDENT

statement       ::= simple_statement NEWLINE
                  | compound_statement

simple_statement::= let_statement
                  | const_statement
                  | assignment
                  | discard
                  | return_statement
                  | "break" [ IDENT ]
                  | "continue" [ IDENT ]
                  | "pass"
                  | defer_simple
                  | expression_statement

compound_statement
                ::= if_statement
                  | while_statement
                  | for_statement
                  | match_statement
                  | defer_block
                  | binding_with_handler
                  | handler_statement
                  | nested_function
                  | match_binding

nested_function ::= { decorator NEWLINE } function_decl
```

### 5.1 Bindings and Assignment

```ebnf
let_statement   ::= "let" binding_target [ ":" type ] [ "=" rhs ]
const_statement ::= "const" binding_target [ ":" type ] "=" rhs
binding_target  ::= IDENT
                  | "(" list(binding_target) ")"

assignment      ::= place assign_op rhs
                  | "(" list(place) ")" "=" rhs                  (* tuple destructuring assignment *)
assign_op       ::= "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>="
place           ::= postfix_expr                                  (* checked to be a place after parsing *)
discard         ::= "_" "=" rhs

return_statement::= "return" [ rhs ]
expression_statement ::= expr

rhs             ::= expr
                  | if_expr
                  | lambda
```

### 5.2 Handlers (`catch:` and `else:` Blocks)

A `catch` or `else` fallback followed by `:` and a block is a statement form, because it contains a block.

```ebnf
binding_with_handler
                ::= ( "let" | "const" ) binding_target [ ":" type ] "=" expr handler
                  | place "=" expr handler
                  | "return" expr handler
handler_statement
                ::= expr handler
handler         ::= "catch" [ IDENT ] ":" block
                  | "else" ":" block
```

In `binding_with_handler`, the `expr` is parsed up to, and not including, the last top-level `catch` or `else` of the line; an inline fallback (`a catch 0`) stays part of `expr`.

### 5.3 Conditionals and Loops

```ebnf
if_statement    ::= "if" condition ":" block
                    { "elif" condition ":" block }
                    [ "else" ":" block ]
condition       ::= expr
                  | ( "const" | "let" ) pattern "=" expr          (* if const / if let *)

while_statement ::= [ label ] "while" condition ":" block
for_statement   ::= [ label ] "for" [ "let" ] for_pattern "in" expr ":" block
for_pattern     ::= pattern { "," pattern }                       (* top-level tuple without parentheses *)
label           ::= IDENT ":"
```

A statement that starts with `IDENT ":"` is a labeled loop; the token after `:` must be `for` or `while`.

### 5.4 Match

```ebnf
match_statement ::= "match" expr ":" NEWLINE INDENT match_arm { match_arm } DEDENT
match_arm       ::= pattern [ "if" expr ] ":" block

match_binding   ::= ( ( "let" | "const" ) binding_target [ ":" type ] "=" | place "=" | "return" )
                    match_expr
match_expr      ::= "match" expr ":" NEWLINE INDENT match_expr_arm { match_expr_arm } DEDENT
match_expr_arm  ::= pattern [ "if" expr ] ":" ( expr | lambda | if_expr ) NEWLINE
```

The expression form of `match` exists only as the complete right-hand side of a binding, an assignment, or a `return` (SPEC Section 9), which is why it appears in `match_binding` and not in `expr`. A `match_expr` used as a call argument or inside parentheses is therefore a syntax error.

### 5.5 Defer

```ebnf
defer_simple    ::= ( "defer" | "errdefer" ) simple_statement
defer_block     ::= ( "defer" | "errdefer" ) ":" block
```

---

## 6. Expressions

Expressions follow the 16 precedence levels of SPEC Section 0, from lowest to highest. Each rule is written for a Pratt parser; the binding powers are given in Section 6.12.

### 6.1 Fallback (Level 16, Right-Associative)

```ebnf
expr            ::= effect_expr [ ( "catch" | "else" ) expr ]
```

`a() catch b() catch 0` parses as `a() catch (b() catch 0)`. A `catch` or `else` followed by `:` is a handler (Section 5.2), not this rule.

### 6.2 Prefix Effects (Level 15)

```ebnf
effect_expr     ::= ( "try" | "await" | "spawn" ) effect_expr
                  | or_expr
```

`spawn` shares this level with `try` and `await`, and the same placement rules (Section 9). Its operand must be a call.

### 6.3 Logical Operators (Levels 12 to 14)

```ebnf
or_expr         ::= and_expr { "or" and_expr }
and_expr        ::= not_expr { "and" not_expr }
not_expr        ::= "not" not_expr
                  | comparison
```

### 6.4 Comparison and Range (Levels 10 and 11, Non-Associative)

```ebnf
comparison      ::= range_expr [ comp_op range_expr ]
comp_op         ::= "==" | "!=" | "<" | "<=" | ">" | ">="
range_expr      ::= cast_expr [ ( ".." | "..=" ) cast_expr ]
```

`a < b < c` is a syntax error: after a comparison, another comparison operator cannot follow.

### 6.5 Cast, View, and Type Test (Level 9, Non-Associative)

```ebnf
cast_expr       ::= bitor_expr [ ( "as" | "as?" | "is" ) type ]
```

### 6.6 Bitwise, Shift, and Arithmetic (Levels 3 to 8, Left-Associative)

```ebnf
bitor_expr      ::= bitxor_expr { "|" bitxor_expr }
bitxor_expr     ::= bitand_expr { "^" bitand_expr }
bitand_expr     ::= shift_expr { "&" shift_expr }
shift_expr      ::= additive_expr { ( "<<" | ">>" ) additive_expr }
additive_expr   ::= mult_expr { ( "+" | "-" ) mult_expr }
mult_expr       ::= unary_expr { ( "*" | "/" | "%" ) unary_expr }
```

### 6.7 Unary (Level 2, Right-Associative)

```ebnf
unary_expr      ::= ( "-" | "~" ) unary_expr
                  | postfix_expr
```

### 6.8 Postfix (Level 1, Left-Associative)

```ebnf
postfix_expr    ::= primary { postfix_op }
postfix_op      ::= "(" [ list(argument) ] ")"                    (* call *)
                  | "[" list(bracket_item) "]"                    (* index-or-instantiate *)
                  | "." IDENT                                     (* member *)
                  | "." INT_LITERAL                               (* tuple field: decimal, no "_" *)

argument        ::= [ "let" ] expr
                  | IDENT "=" expr                                (* named argument *)
                  | lambda
                  | if_expr

bracket_item    ::= expr
                  | type_only
type_only       ::= "const" type
                  | "self" type
                  | fn_type
```

**Index-or-instantiate:** `a[b]` produces a neutral `IndexOrInstantiate` node, whatever `a` and `b` are (SPEC Section 0). The resolver later decides whether `a` names a generic type or function (instantiation, with each item read as a type) or a value (indexing, with a single item read as an expression, possibly a range). A `bracket_item` that is a `type_only` forces instantiation. `x.0.1` lexes `0.1` as a float; the lexer splits it into `"." INT_LITERAL "." INT_LITERAL` when the previous token is `.`.

### 6.9 Primary Expressions

```ebnf
primary         ::= INT_LITERAL | FLOAT_LITERAL | CHAR_LITERAL
                  | STRING | RAW_STRING | FSTRING | ML_STRING | ML_RAW | ML_FSTRING
                  | "true" | "false"
                  | IDENT
                  | "self" | "Self" | "super"
                  | primitive_type                                (* int.MAX, char.from_int(n) *)
                  | "(" expr ")"
                  | "(" if_expr ")"
                  | "(" lambda ")"
                  | tuple_literal
                  | list_literal
                  | brace_literal

tuple_literal   ::= "(" expr "," [ list(expr) ] ")"               (* (x,) is a one-element tuple *)
list_literal    ::= "[" [ list(expr) ] "]"
brace_literal   ::= "{" "}"                                       (* empty Dict or Set, by context *)
                  | "{" list(dict_entry) "}"
                  | "{" list(expr) "}"                            (* Set *)
dict_entry      ::= expr ":" expr
```

In a `brace_literal`, the first element decides its kind: if a `:` follows the first top-level expression, every element must be a `dict_entry`; otherwise none may be.

### 6.10 Lambdas

```ebnf
lambda          ::= [ "async" ] "fn" [ capture_list ] "(" [ list(lambda_param) ] ")"
                    [ "->" type ] ":" lambda_body
capture_list    ::= "[" "weak" "self" "]"
lambda_param    ::= IDENT [ ":" type ]
lambda_body     ::= expr
                  | if_expr
```

The body is a single expression on the same logical line; wrapping the lambda in parentheses lets it span several physical lines (Section 2.1).

### 6.11 Conditional Expressions

```ebnf
if_expr         ::= "if" expr ":" branch_expr
                    { "elif" expr ":" branch_expr }
                    "else" ":" branch_expr
branch_expr     ::= effect_expr                                    (* above the fallback level *)
                  | "(" expr ")"
```

An `if_expr` must fit on one logical line, or be wrapped in parentheses. Inside a branch, an `else` fallback needs parentheses: `if c: (opt else 0) else: 1` (SPEC Section 5).

### 6.12 Binding Powers

| Level | Operators | Left power | Right power |
| :---: | :--- | :---: | :---: |
| 16 | `catch`, `else` | 2 | 1 |
| 15 | `try`, `await`, `spawn` (prefix) | — | 3 |
| 14 | `or` | 4 | 5 |
| 13 | `and` | 6 | 7 |
| 12 | `not` (prefix) | — | 9 |
| 11 | `==` `!=` `<` `<=` `>` `>=` | 10 | 11 (non-associative) |
| 10 | `..` `..=` | 12 | 13 (non-associative) |
| 9 | `as` `as?` `is` | 14 | type follows (non-associative) |
| 8 | `\|` | 16 | 17 |
| 7 | `^` | 18 | 19 |
| 6 | `&` | 20 | 21 |
| 5 | `<<` `>>` | 22 | 23 |
| 4 | `+` `-` | 24 | 25 |
| 3 | `*` `/` `%` | 26 | 27 |
| 2 | `-` `~` (prefix) | — | 29 |
| 1 | call, `[]`, `.` | 30 | — |

A non-associative operator that meets an operator of the same level on its right is a syntax error.

---

## 7. Types

```ebnf
type            ::= [ "const" | "self" ] base_type
base_type       ::= primitive_type
                  | qualified_name [ type_args ]
                  | "Self"
                  | tuple_type
                  | fn_type
primitive_type  ::= "int" | "float" | "bool" | "str" | "char" | "void"
type_args       ::= "[" list(type_arg) "]"
type_arg        ::= type
                  | expr                                          (* comptime value: N, 3, SIZE * 2 *)
tuple_type      ::= "(" type "," [ list(type) ] ")"
fn_type         ::= [ "async" ] "fn" "(" [ list(type) ] ")" [ "->" type ]
```

- `self T` is valid only in the return type of an instance method, in the parameter types of its function-typed parameters, and as a tuple element in those positions (checked after parsing).
- `fn() -> fn() -> int` associates to the right: the return type of a function type extends as far as possible.
- Inside `type_args`, an item that parses as a type is a type; a `comptime` value argument that is not a bare name must be an expression that cannot be a type (a literal or an operator expression).

---

## 8. Patterns

```ebnf
pattern         ::= alt_pattern { "|" alt_pattern }
alt_pattern     ::= "_"
                  | IDENT                                         (* binding, or a prelude variant: None *)
                  | literal_pattern
                  | range_pattern
                  | variant_pattern
                  | tuple_pattern
                  | "(" pattern ")"

literal_pattern ::= [ "-" ] INT_LITERAL
                  | [ "-" ] FLOAT_LITERAL
                  | CHAR_LITERAL
                  | STRING
                  | "true" | "false"
range_pattern   ::= range_bound ( ".." | "..=" ) range_bound
range_bound     ::= [ "-" ] INT_LITERAL | CHAR_LITERAL | qualified_name   (* comptime constant *)

variant_pattern ::= qualified_name [ "(" variant_args ")" ]
variant_args    ::= list(pattern)                                 (* positional *)
                  | named_field_pattern { "," named_field_pattern } [ "," ".." ] [ "," ]
named_field_pattern ::= IDENT "=" pattern

tuple_pattern   ::= "(" pattern "," [ list(pattern) ] ")"
```

- A bare `IDENT` is a binding, except the prelude variant names `None`, `Some`, `Ok`, and `Err`, which are variant patterns (`None` alone, the others with arguments).
- A `qualified_name` with at least one `.` is always a variant pattern (`Effect.Damage`, `QuestState.Locked`).
- In `range_bound`, a `qualified_name` refers to a `comptime` constant; it is the only place where a name in a pattern does not bind.

---

## 9. Rules Checked After Parsing

The parser accepts these constructs; later phases reject the invalid ones, with dedicated diagnostics:

| Rule | Phase |
| :--- | :--- |
| `try` / `await` / `spawn` only in the positions listed in SPEC Section 0, and `spawn` only on a call | Resolver |
| `place` on the left of an assignment is a mutable place | Type checker |
| `let` marker present exactly on `let` parameters | Type checker |
| Decorators valid for their target; `@public(get)` only on `attr`, module `let`, and `@static attr` | Resolver |
| Bodyless functions only where SPEC Section 6 allows them | Resolver |
| `self T` only in instance-method return types and in the parameter types of their function-typed parameters; `const T` arguments only in `Option`, `Result`, `Weak`, `Generator` (tuple elements included) | Type checker |
| No shadowing of a visible binding; labels unique | Resolver |
| `match` expressions only as complete right-hand sides | Parser (by construction, Section 5.4) |
| Index-or-instantiate resolution | Resolver |
| Exhaustiveness, mandatory `_` arms | Type checker |
| Module-level declarations allowed by SPEC Section 10; `extern_const` only under `@extern` | Resolver |

---

## 10. Decisions Made by This Grammar (Accepted in SPEC v1.6)

These points were not fixed by `SPEC.md` v1.5. They were accepted and are normative in `SPEC.md` v1.6; they are kept here as a summary.

1. **Block comments do not nest.** The first `*/` closes the comment.
2. **Doc comments:** only a `///` that starts a line is a doc comment; `////` is an ordinary comment; one leading space is stripped from the text.
3. **Tabs:** allowed between tokens, forbidden only in leading indentation.
4. **Escapes:** `\0` and `\'` are added to the escape list; an unknown escape is an error.
5. **Float literals** need digits on both sides of the point (`1.0`, not `1.` or `.5`).
6. **`spawn` precedence:** same level and same placement rules as `try` and `await`.
7. **Multi-line imports:** `from m import (a, b, c)` with parentheses, so long import lists can span lines.
8. **`catch` without a name:** `catch:` is allowed when the block does not use the error.
9. **Labeled `break` and `continue`:** the label follows the keyword directly (`break rows`).
10. **Brace literals:** the first element decides between `Dict` and `Set`.