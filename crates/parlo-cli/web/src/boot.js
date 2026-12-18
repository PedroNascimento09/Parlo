(function () {
  var stored = null;
  try {
    stored = localStorage.getItem("parlo.theme");
  } catch (error) {
    stored = null;
  }
  var forced = null;
  try {
    forced = new URLSearchParams(location.search).get("theme");
  } catch (error) {
    forced = null;
  }
  var choice =
    forced === "dark" || forced === "light" ? forced : stored || "system";
  var dark =
    choice === "dark" ||
    (choice === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
  document.documentElement.dataset.themeChoice = choice;
})();
