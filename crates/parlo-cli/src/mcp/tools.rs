use super::*;

pub fn tools() -> Value {
    json!([
        {
            "name": "list_meetings",
            "description": "Every meeting kept on this computer, with its id, title, time, line count and speakers.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "ask_meetings",
            "description": "Answer a question from the transcripts and quote the lines used, with the meeting title, the speaker and the minute.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "question": { "type": "string", "description": "What to look for in the meetings." },
                },
                "required": ["question"],
                "additionalProperties": false,
            },
        },
        {
            "name": "meeting_notes",
            "description": "One meeting as Markdown: its decisions, action items, notes and the transcript.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The meeting id from list_meetings." },
                },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
        {
            "name": "recent_dictations",
            "description": "The most recent dictations kept in the library, newest first.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 },
                },
                "additionalProperties": false,
            },
        },
        {
            "name": "list_models",
            "description": "Every model in the catalogue with its licence, download size, languages, devices and whether it is installed.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "list_engines",
            "description": "The speech and translation engines Parlo knows, with their licence, hardware, fidelity and availability.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "capabilities",
            "description": "What this Parlo server can do, which transports it speaks, how it authenticates and where audio stays.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "search_dictations",
            "description": "Search past dictations by their text, translation or program, newest first.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "The words to look for." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 },
                },
                "required": ["query"],
                "additionalProperties": false,
            },
        },
        {
            "name": "favourite_dictations",
            "description": "The dictations marked as favourites, newest first.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 },
                },
                "additionalProperties": false,
            },
        },
        {
            "name": "meeting_transcript",
            "description": "One meeting's transcript as structured lines, with millisecond times, speaker labels and the names applied to them.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The meeting id from list_meetings." },
                },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
        {
            "name": "meeting_actions",
            "description": "The action items found in one meeting, with the owner, the due phrase and the line that supports each one.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The meeting id from list_meetings." },
                },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
        {
            "name": "bind_voice",
            "description": "Bind this client to one of the voices on this computer, so every later call from the same client resolves to it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "voice": { "type": "string", "description": "A voice id from list_models, such as voice-pt or voice-en." },
                },
                "required": ["voice"],
                "additionalProperties": false,
            },
        },
        {
            "name": "agent_voice",
            "description": "The voice bound to the client that is connected, and whether it has one.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "list_voice_packs",
            "description": "The voice packs kept on this computer, each with the voices it carries.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "list_voices",
            "description": "Every voice this computer offers, with its engine, language and whether it is installed. The HTTP route /v1/voices/{voice_id}/preview reads a sample sentence in any of them.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "language": { "type": "string", "description": "Two-letter language code to filter by, such as pt or en." },
                },
                "additionalProperties": false,
            },
        },
        {
            "name": "meeting_decisions",
            "description": "The decisions found in one meeting, with the speaker, the time and the decision each one replaces.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The meeting id from list_meetings." },
                },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
    ])
}
