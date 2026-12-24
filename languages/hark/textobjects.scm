(rule_declaration
  body: (rule_body
    "{"
    (_)* @function.inside
    "}")) @function.around

(comment)+ @comment.around
