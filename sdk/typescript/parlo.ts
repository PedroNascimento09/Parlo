// Generated from docs/openapi.json by tools/openapi_sdk.py. Do not edit.

export interface ApiError {
  error: { message: string; type?: string; param?: string | null; };
}

export interface Voice {
  voice_id: string;
  name: string;
  category: "premade" | "cloned";
  labels?: { source?: string; engine?: string; language?: string; installed?: boolean; licence?: string; accent?: "american" | "british"; gender?: "female" | "male"; variant?: string; tier?: "read" | "expressive" | "clone"; size_mb?: number; };
  metadata_sources?: { accent?: string; gender?: string; variant?: string; };
}

export interface Model {
  id: string;
  object: string;
  owned_by?: string;
  kind?: string;
  feature?: string;
  installed: boolean;
  licence: string;
  languages: string[];
  default?: boolean;
}

export interface SpeechRequest {
  input: string;
  voice?: string;
  response_format?: "wav" | "pcm" | "mp3";
  speed?: number;
  emotion?: number;
  instructions?: string;
  paragraph_gap_ms?: number;
  trim_silence?: boolean;
  stream?: boolean;
}

export interface Transcription {
  text: string;
}

export interface Job {
  id: string;
  kind: string;
  state: "queued" | "running" | "done" | "failed" | "cancelled";
  stage?: string | null;
  progress?: number;
}

export interface ParloOptions {
  baseUrl?: string;
  token: string;
  fetch?: typeof fetch;
}

export class ParloError extends Error {
  status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

export class Parlo {
  private baseUrl: string;
  private token: string;
  private doFetch: typeof fetch;
  constructor(options: ParloOptions) {
    this.baseUrl = (options.baseUrl || "http://127.0.0.1:8787").replace(/\/+$/, "");
    this.token = options.token;
    this.doFetch = options.fetch || fetch;
  }

  private async send<T>(method: string, path: string, query?: Record<string, unknown>, body?: unknown): Promise<T> {
    const url = new URL(this.baseUrl + path);
    if (query) {
      for (const [key, value] of Object.entries(query)) {
        if (value !== undefined && value !== null && value !== "") url.searchParams.set(key, String(value));
      }
    }
    const headers: Record<string, string> = { "x-parlo-token": this.token };
    let payload: BodyInit | undefined;
    if (body instanceof FormData) payload = body;
    else if (body !== undefined) {
      headers["content-type"] = "application/json";
      payload = JSON.stringify(body);
    }
    const response = await this.doFetch(url.toString(), { method, headers, body: payload as BodyInit });
    if (!response.ok) {
      let message = response.statusText || "Parlo answered " + response.status;
      try {
        const payload = await response.json();
        const detail = payload && (payload.error || payload.detail);
        if (detail && typeof detail === "object" && typeof detail.message === "string") message = detail.message;
        else if (typeof detail === "string") message = detail;
      } catch (ignored) {
        void ignored;
      }
      throw new ParloError(response.status, message);
    }
    const type = response.headers.get("content-type") || "";
    if (type.includes("application/json")) return (await response.json()) as T;
    if (type.startsWith("text/")) return (await response.text()) as T;
    return (await response.blob()) as T;
  }

  async listModels(): Promise<{ object?: string; data?: Model[]; }> {
    return this.send("GET", `/v1/models`);
  }

  async createTranscription(body: FormData): Promise<Transcription> {
    return this.send("POST", `/v1/audio/transcriptions`, undefined, body);
  }

  async createTranslation(body: FormData): Promise<Transcription> {
    return this.send("POST", `/v1/audio/translations`, undefined, body);
  }

  async createSpeech(body: SpeechRequest): Promise<Blob> {
    return this.send("POST", `/v1/audio/speech`, undefined, body);
  }

  async listVoices(query?: { search?: string; gender?: "female" | "male"; accent?: "american" | "british"; variant?: string; }): Promise<{ voices?: Voice[]; }> {
    return this.send("GET", `/v1/voices`, query);
  }

  async getVoice(voiceId: string): Promise<Voice> {
    return this.send("GET", `/v1/voices/${encodeURIComponent(voiceId)}`);
  }

  async createVoiceSpeech(voiceId: string, body: { text: string; model_id?: string; output_format?: string; seed?: number; paragraph_gap_ms?: number; trim_silence?: boolean; voice_settings?: { speed?: number; style_exaggeration?: number; style?: number; stability?: number; similarity?: number; similarity_boost?: number; use_speaker_boost?: boolean; }; }, query?: { output_format?: "mp3_44100_128" | "mp3_44100_192" | "wav_16000" | "pcm_16000"; }): Promise<Blob> {
    return this.send("POST", `/v1/text-to-speech/${encodeURIComponent(voiceId)}`, query, body);
  }

  async createDialogue(body: { inputs: { text: string; voice_id: string; }[]; output_format?: string; }): Promise<Blob> {
    return this.send("POST", `/v1/text-to-dialogue`, undefined, body);
  }

  async listJobs(): Promise<{ object?: string; data?: Job[]; }> {
    return this.send("GET", `/v1/jobs/`);
  }

  async getJob(jobId: string): Promise<Job> {
    return this.send("GET", `/v1/jobs/${encodeURIComponent(jobId)}`);
  }

  async cancelJob(jobId: string): Promise<void> {
    return this.send("POST", `/v1/jobs/${encodeURIComponent(jobId)}/cancel`);
  }

  async getDubbing(dubbingId: string): Promise<void> {
    return this.send("GET", `/dub/${encodeURIComponent(dubbingId)}`);
  }

}
