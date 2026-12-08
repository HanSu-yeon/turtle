export const BASELINE_UPDATED_EVENT = "posture-baseline-updated";

// Emitted by the Rust side when the main window's close button hides it.
export const MAIN_WINDOW_HIDDEN_EVENT = "main-window-hidden";

// Emitted by the main window after it releases its camera stream. On macOS,
// WebKit mutes an earlier getUserMedia track when another page in the app
// requests the camera, so once the main window starts its camera the
// overlay's own track goes silent — and stays silent even after the main
// window stops. The overlay re-requests the camera on this event to become
// the active capturer again. (WebView2 on Windows allows concurrent capture,
// so the re-request there is just a harmless brief restart.)
export const MAIN_CAMERA_STOPPED_EVENT = "main-camera-stopped";

// While the main window has the camera, the overlay's own track is muted on
// macOS (see above), so its detection is frozen. The main window streams its
// live posture result instead, every detection tick, and the overlay drives
// the turtle from that until the stream goes quiet.
export const MAIN_POSTURE_EVENT = "main-posture-state";
export const MAIN_POSTURE_STALE_MS = 1500;

export interface MainPosturePayload {
  smoothedState: "GOOD" | "WARNING" | "BAD" | null;
  badDurationMs: number;
}

export type OverlayStage = "idle" | "peek" | "full";
export type OverlayMood = "bad" | "happy";

// Tuned down from the spec's original 3s/5s after live testing felt too
// slow — peek fires fast enough to read as "reacting to me", full escalation
// still waits long enough that a quick glance at the screen doesn't trigger
// it. Easy to retune here if it overshoots the other way.
export const PEEK_MS = 1200;
export const FULL_MS = 4000;
export const HAPPY_HOLD_MS = 2200;
