; INCAR highlighting for Zed (tree-sitter-vasp-incar)

(tag) @variable

"=" @operator
";" @punctuation.delimiter

(number) @number
(boolean) @boolean
(quoted_string) @string
(bare_string) @string

(repetition
  (number) @number
  "*" @operator)

(comment) @comment

(image_block
  "{" @punctuation.bracket
  "}" @punctuation.bracket)
