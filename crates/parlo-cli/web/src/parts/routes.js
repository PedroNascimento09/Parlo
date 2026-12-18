
  var VOICE_PAGES = {
    design: pageVoiceDesign
  };

  SETTINGS_PAGES.keys = pageShortcuts;
  SETTINGS_PAGES.setup = pageSettingsSetup;
  SETTINGS_PAGES.appearance = pageSettingsAppearance;
  SETTINGS_PAGES.about = pageSettingsAbout;
  SETTINGS_PAGES.privacy = pageSettingsPrivacy;
  SETTINGS_PAGES["voice-library"] = pageSettingsVoiceLibrary;
  SETTINGS_PAGES.licences = pageSettingsLicences;
  SETTINGS_PAGES.credits = pageSettingsCredits;
  SETTINGS_PAGES.updates = pageSettingsUpdates;
  ["mic", "dictation", "dictation-text", "dictation-words", "pronunciation", "style", "voice", "sound"].forEach(function (pageId) {
    delete SETTINGS_PAGES[pageId];
  });
  PAGES.welcome = pageWelcome;
  TITLES.welcome = "Welcome";

