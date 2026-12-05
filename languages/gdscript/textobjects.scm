(class_definition
  (class_body) @class.inside) @class.around

(function_definition
  (body) @function.inside) @function.around

(comment) @comment.inside
(comment)+ @comment.around
