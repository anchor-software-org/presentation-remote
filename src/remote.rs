//! What the phone shows, and what each button does.

use std::time::Instant;

use serde_json::{Value, json};

use crate::{
    keyboard::{Key, Shortcut, Status},
    timer::Timer,
};

const MINUTES: [u64; 8] = [0, 5, 10, 15, 20, 30, 45, 60];

#[derive(Default)]
pub struct Remote {
    pub timer: Timer,
    pub keyboard: Status,
    google_slides: bool,
    minutes: u64,
}

impl Remote {
    /// Applies a message from Anchor and returns the keys to press, if any.
    pub fn handle(&mut self, message: &Value, now: Instant) -> Option<Shortcut> {
        let choice = message["select"].as_str();
        let shortcut: Shortcut = match message["action_id"].as_str()? {
            // Clickers send Page Up and Page Down, so every slide program knows them.
            "next" => &[Key::PageDown],
            "previous" => &[Key::PageUp],
            "black" => &[Key::B],
            "end" => &[Key::Escape],
            // F5 on its own would reload the Google Slides tab.
            "start" if self.google_slides => &[Key::Control, Key::Shift, Key::F5],
            "start" => &[Key::F5],
            "timer" => {
                if self.timer.running() { self.timer.pause(now) } else { self.timer.start(now) }
                return None;
            }
            "reset" => {
                self.timer.reset(now);
                return None;
            }
            "program" => {
                self.google_slides = choice? == "google";
                return None;
            }
            "length" => {
                self.minutes = choice?.parse().ok().filter(|m| MINUTES.contains(m))?;
                return None;
            }
            _ => return None,
        };
        // Presses made while the permission window is open would all land at once later.
        if self.keyboard == Status::AskingPermission {
            return None;
        }
        match message["action_id"].as_str()? {
            "start" => self.timer.start(now),
            "end" => self.timer.pause(now),
            _ => {}
        }
        Some(shortcut)
    }

    pub fn view(&self, now: Instant) -> Value {
        let mut rows = Vec::new();
        match &self.keyboard {
            Status::Ready => {}
            Status::AskingPermission => {
                rows.push(text("Allow remote control in the window on your PC.", "warning"));
            }
            Status::Failed(why) => rows.push(text(why, "danger")),
        }
        rows.push(grid(2, &[button("previous", "Previous", ""), button("next", "Next", "primary")]));
        rows.push(grid(3, &[
            button("start", "Start", ""),
            button("black", "Black", ""),
            button("end", "End", ""),
        ]));
        rows.push(json!({"type": "divider"}));
        rows.extend(self.times(now));
        let toggle = if self.timer.running() { "Pause timer" } else { "Start timer" };
        rows.push(grid(2, &[button("timer", toggle, ""), button("reset", "Reset", "")]));
        let lengths = MINUTES.map(|m| {
            let label = if m == 0 { "No limit".into() } else { format!("{m} min") };
            json!({"value": m.to_string(), "label": label})
        });
        rows.push(json!({"type": "select", "id": "length", "label": "Talk length",
            "selected": self.minutes.to_string(), "options": lengths}));
        rows.push(json!({"type": "select", "id": "program", "label": "Slides are in",
            "selected": if self.google_slides { "google" } else { "other" }, "options": [
                {"value": "other", "label": "LibreOffice, PowerPoint, PDF"},
                {"value": "google", "label": "Google Slides"},
            ]}));
        rows.push(json!({"type": "text", "emphasis": "caption", "tone": "muted",
            "text": "Click your slides on the PC first. Buttons act on the window in use there."}));
        json!({"type": "vstack", "gap": 12, "children": rows})
    }

    fn times(&self, now: Instant) -> Vec<Value> {
        let elapsed = self.timer.elapsed(now).as_secs();
        if self.minutes == 0 {
            return vec![metric("Time", clock(elapsed), "default")];
        }
        let total = self.minutes * 60;
        let used = elapsed as f64 / total as f64;
        let tone = if used >= 1.0 {
            "danger"
        } else if used >= 0.8 {
            "warning"
        } else {
            "primary"
        };
        let left = if elapsed > total {
            metric("Over by", clock(elapsed - total), tone)
        } else {
            metric("Left", clock(total - elapsed), tone)
        };
        vec![
            grid(2, &[metric("Time", clock(elapsed), "default"), left]),
            json!({"type": "progress", "label": "Talk", "value": used.min(1.0), "tone": tone}),
        ]
    }
}

fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn text(text: &str, tone: &str) -> Value {
    json!({"type": "text", "text": text, "tone": tone})
}

fn grid(columns: u32, children: &[Value]) -> Value {
    json!({"type": "grid", "columns": columns, "gap": 8, "children": children})
}

fn metric(label: &str, value: String, tone: &str) -> Value {
    json!({"type": "metric", "label": label, "value": value, "tone": tone})
}

fn button(id: &str, label: &str, tone: &str) -> Value {
    let tone = if tone.is_empty() { "default" } else { tone };
    json!({"type": "button", "id": id, "label": label, "tone": tone})
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn press(remote: &mut Remote, id: &str, now: Instant) -> Option<Shortcut> {
        remote.handle(&json!({"type": "event", "action_id": id, "click": true}), now)
    }

    fn choose(remote: &mut Remote, id: &str, value: &str) {
        let message = json!({"type": "event", "action_id": id, "select": value});
        assert_eq!(remote.handle(&message, Instant::now()), None);
    }

    #[test]
    fn buttons_press_the_keys_a_clicker_would() {
        let now = Instant::now();
        let mut remote = Remote::default();
        assert_eq!(press(&mut remote, "next", now), Some(&[Key::PageDown][..]));
        assert_eq!(press(&mut remote, "previous", now), Some(&[Key::PageUp][..]));
        assert_eq!(press(&mut remote, "start", now), Some(&[Key::F5][..]));
        choose(&mut remote, "program", "google");
        let google = Some(&[Key::Control, Key::Shift, Key::F5][..]);
        assert_eq!(press(&mut remote, "start", now), google);
        assert_eq!(press(&mut remote, "unknown", now), None);
        assert_eq!(remote.handle(&json!({"type": "init"}), now), None);
    }

    #[test]
    fn the_timer_follows_the_slideshow() {
        let start = Instant::now();
        let mut remote = Remote::default();
        press(&mut remote, "start", start);
        assert!(remote.timer.running());
        press(&mut remote, "end", start + Duration::from_secs(90));
        assert!(!remote.timer.running());
        assert_eq!(remote.timer.elapsed(start + Duration::from_secs(500)).as_secs(), 90);
    }

    #[test]
    fn presses_are_dropped_while_permission_is_pending() {
        let now = Instant::now();
        let mut remote = Remote { keyboard: Status::AskingPermission, ..Default::default() };
        assert_eq!(press(&mut remote, "start", now), None);
        assert!(!remote.timer.running());
        remote.keyboard = Status::Ready;
        assert!(press(&mut remote, "start", now).is_some());
    }

    #[test]
    fn a_time_limit_shows_what_is_left() {
        let start = Instant::now();
        let mut remote = Remote::default();
        choose(&mut remote, "length", "7"); // not offered
        assert_eq!(remote.minutes, 0);
        choose(&mut remote, "length", "5");
        press(&mut remote, "timer", start);
        let shown = |seconds| remote.view(start + Duration::from_secs(seconds)).to_string();
        assert!(shown(60).contains(r#""label":"Left","tone":"primary","type":"metric","value":"4:00""#));
        assert!(shown(270).contains(r#""label":"Left","tone":"warning","type":"metric","value":"0:30""#));
        assert!(shown(330).contains(r#""label":"Over by","tone":"danger","type":"metric","value":"0:30""#));
        assert_eq!(clock(3_725), "1:02:05");
    }
}
