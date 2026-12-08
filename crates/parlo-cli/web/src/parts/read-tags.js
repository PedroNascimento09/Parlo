  var READ_TAG_GROUPS = [
    ["Pauses", [["Pause", "[pause]"], ["Long pause", "[long pause]"], ["Short pause", "[short pause]"], ["Sigh", "[sigh]"]]],
    ["Volume", [["Louder", "[louder]"], ["Quieter", "[quieter]"], ["Normal", "[normal]"]]],
    ["Delivery", [["Whispering", "[whispering]"], ["Shouting", "[shouting]"], ["Excited", "[excited]"], ["Calm", "[calm]"], ["Sad", "[sad]"], ["Angry", "[angry]"], ["Laughing", "[laughing]"]]],
    ["Pace", [["Very slow", "[very slow]"], ["Slow", "[slow]"], ["Fast", "[fast]"]]],
    ["Tone", [["Warm", "[warm]"], ["Bright", "[bright]"], ["Serious", "[serious]"], ["Playful", "[playful]"], ["Surprised", "[surprised]"], ["Tender", "[tender]"], ["Confident", "[confident]"], ["Dramatic", "[dramatic]"], ["Tired", "[tired]"]]]
  ];

  var READ_EXAMPLE =
    "Bom dia. [short pause] Esta é a voz que lê para si, neste computador. [warm] Sem rede, sem conta, sem limites. [long pause] [excited] E sem pressa.";

  function readTags() {
    var groups = READ_TAG_GROUPS.map(function (group) {
      return (
        '<optgroup label="' +
        esc(group[0]) +
        '">' +
        group[1]
          .map(function (tag) {
            return '<option value="' + esc(tag[1]) + '">' + esc(tag[0]) + "</option>";
          })
          .join("") +
        "</optgroup>"
      );
    }).join("");
    return (
      '<div class="read-tools">' +
      '<label class="read-tools-select">' +
      '<select class="select" id="read-tag" aria-label="Insert a tag"><option value="">Insert a tag…</option>' +
      groups +
      "</select></label>" +
      '<button class="btn btn-sm" data-act="read-example">Try an example</button>' +
      "</div>"
    );
  }
