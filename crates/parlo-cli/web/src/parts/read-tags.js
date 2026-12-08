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
    return (
      '<div class="read-tags">' +
      READ_TAG_GROUPS.map(function (group) {
        return (
          '<div class="read-tag-group"><span class="field-label">' +
          esc(group[0]) +
          '</span><div class="chips">' +
          group[1]
            .map(function (tag) {
              return '<button class="chip" data-act="read-tag" data-tag="' + esc(tag[1]) + '">' + esc(tag[0]) + "</button>";
            })
            .join("") +
          "</div></div>"
        );
      }).join("") +
      '<div class="read-tag-group"><span class="field-label">Example</span><div class="chips">' +
      '<button class="chip" data-act="read-example">Try an example</button></div></div>' +
      "</div>"
    );
  }
