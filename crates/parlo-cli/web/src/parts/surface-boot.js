  var SURFACES = { island: bootIsland, captions: bootCaptions, live: bootLive, "meeting-pad": bootMeetingPad };
  var surfaceName = location.pathname.replace(/^\/+|\/+$/g, "");

  if (SURFACES[surfaceName]) {
    document.documentElement.dataset.surface = surfaceName;
    SURFACES[surfaceName]();
  }
