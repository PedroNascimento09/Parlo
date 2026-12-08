  function spectrum(_seed, size) {
    return '<span class="spectrum" style="--size:' + (size || 40) + 'px"></span>';
  }

  function spectrumColour(colour, size) {
    return '<span class="spectrum flat" style="--flat:' + esc(colour) + ";--size:" + (size || 40) + 'px"></span>';
  }

