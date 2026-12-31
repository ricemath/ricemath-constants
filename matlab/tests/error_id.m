function id = error_id(f)
  id = '';
  try
    f();
  catch err
    id = err.identifier;
    if isempty(strfind(err.message, ':'))
      error('test: message of %s has no argument name', id);
    end
  end
end
