  function spectrumColour(colour, size) {
    return '<span class="spectrum flat" style="--flat:' + esc(colour) + ";--size:" + (size || 40) + 'px"></span>';
  }

