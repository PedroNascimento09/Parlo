  function pad(number) {
    return String(number).padStart(2, "0");
  }

  function dayOf(date) {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
  }

  function fmtWhen(seconds) {
    if (!seconds) return "";
    var stamp = new Date(seconds * 1000);
    var now = new Date();
    var time = pad(stamp.getHours()) + ":" + pad(stamp.getMinutes());
    if (dayOf(stamp) === dayOf(now)) return "Today " + time;
    var yesterday = new Date(now.getTime() - 86400000);
    if (dayOf(stamp) === dayOf(yesterday)) return "Yesterday " + time;
    var months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    return stamp.getDate() + " " + months[stamp.getMonth()];
  }

  function fmtDuration(seconds) {
    var whole = Math.max(0, Math.round(seconds || 0));
    var hours = Math.floor(whole / 3600);
    var minutes = Math.floor((whole % 3600) / 60);
    if (hours) return hours + ":" + pad(minutes) + ":" + pad(whole % 60);
    return minutes + ":" + pad(whole % 60);
  }

  function fmtBytes(bytes) {
    var value = Number(bytes) || 0;
    if (value >= 1073741824) return (value / 1073741824).toFixed(1) + " GB";
    if (value >= 1048576) return Math.round(value / 1048576) + " MB";
    if (value >= 1024) return Math.round(value / 1024) + " KB";
    return value + " B";
  }

  function words(text) {
    var trimmed = String(text || "").trim();
    return trimmed ? trimmed.split(/\s+/).length : 0;
  }

  function modeLabel(entry) {
    if (entry.translation) return "Translation";
    return "Dictation";
  }

