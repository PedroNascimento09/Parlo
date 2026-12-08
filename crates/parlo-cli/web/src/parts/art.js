  var SPECTRUM_HUE = { dictate: 14, meetings: 232, voices: 304, translate: 158, library: 36, models: 204 };

  function spectrumHue(seed) {
    if (SPECTRUM_HUE[seed] !== undefined) return SPECTRUM_HUE[seed];
    var text = String(seed || "parlo");
    var hue = 0;
    for (var index = 0; index < text.length; index += 1) {
      hue = (hue * 31 + text.charCodeAt(index)) % 360;
    }
    return hue;
  }

  function spectrum(seed, size) {
    return '<span class="spectrum" style="--h:' + spectrumHue(seed) + ";--size:" + (size || 40) + 'px"></span>';
  }

  function spectrumColour(colour, size) {
    return '<span class="spectrum flat" style="--flat:' + esc(colour) + ";--size:" + (size || 40) + 'px"></span>';
  }

