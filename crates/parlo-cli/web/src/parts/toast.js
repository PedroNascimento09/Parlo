
  function toast(message, tone) {
    var line = document.createElement("div");
    line.className = "toast";
    if (tone) line.dataset.tone = tone;
    line.innerHTML = icon(tone === "warn" ? "alert" : "check") + "<span>" + esc(message) + "</span>";
    toasts.appendChild(line);
    setTimeout(function () {
      line.remove();
    }, 4200);
  }

  function failed(error) {
    toast((error && error.message) || "That did not work. Try again.", "warn");
  }

