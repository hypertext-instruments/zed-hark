(rule_declaration
  ["private" "global"]* @context
  "rule" @context
  name: (identifier) @name) @item

(const_declaration
  "const" @context
  name: (identifier) @name) @item

(external_declaration
  "external" @context
  type: (type) @context
  name: (identifier) @name) @item

(pattern_definition
  name: (pattern_identifier) @name) @item

(set_definition
  name: (identifier) @name) @item
