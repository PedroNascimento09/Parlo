  function icon(name, size) {
    return (
      '<svg aria-hidden="true" style="inline-size:' +
      (size || 16) +
      'px;block-size:' +
      (size || 16) +
      'px"><use href="#i-' +
      name +
      '"/></svg>'
    );
  }

