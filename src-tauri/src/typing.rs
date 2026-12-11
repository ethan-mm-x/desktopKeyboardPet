use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::words::Word;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PracticeMode {
    Feed,
    Tricky,
    Clean,
    Words,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Segment {
    Literal { text: String },
    Pinyin {
        han: String,
        py: String,
        focus: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        phonetic: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentView {
    pub kind: String,
    pub text: String,
    pub han: Option<String>,
    pub py: Option<String>,
    pub phonetic: Option<String>,
    pub typed: String,
    pub status: String,
    pub active: bool,
    pub focus: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypingSession {
    pub mode: PracticeMode,
    pub target: String,
    pub typed: String,
    pub segments: Vec<Segment>,
    /// Index of the current pinyin segment within `segments`
    pub active_seg: usize,
    /// Typed keys per segment (parallel to `segments`, literals stay empty)
    pub seg_typed: Vec<String>,
    /// Whether any wrong key was ever typed in each segment (survives backspace)
    pub seg_missed: Vec<bool>,
    pub correct: u32,
    pub total: u32,
    pub finished: bool,
    pub poop_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypingView {
    pub mode: PracticeMode,
    pub target: String,
    pub typed: String,
    pub caret: usize,
    pub correct: u32,
    pub total: u32,
    pub accuracy: f64,
    pub progress: f64,
    pub finished: bool,
    pub expected_key: Option<String>,
    pub poop_id: Option<String>,
    pub segments: Vec<SegmentView>,
    pub active_anchor: Option<usize>,
    pub hint_pinyin: Option<String>,
}

const FEED_PROMPTS: &[&str] = &[
    "a soft bun for the pet",
    "fresh milk and berries",
    "type each letter carefully",
    "happy morning practice",
    "keep the food bowl full",
    "practice makes progress",
    "cute pet loves snacks",
    "focus on steady rhythm",
];

const CLEAN_PROMPTS: &[&str] = &[
    "clean",
    "scoop",
    "tidy up",
    "fresh air",
    "all clean",
];

const TRICKY_JSON: &str = include_str!("../../assets/lessons/zh-tricky.json");

/// 易错句库：由 `npm run gen:tricky` 从 assets/lessons/zh-tricky.txt 生成
fn tricky_bank() -> &'static [Vec<Segment>] {
    static BANK: OnceLock<Vec<Vec<Segment>>> = OnceLock::new();
    BANK.get_or_init(|| serde_json::from_str(TRICKY_JSON).expect("invalid zh-tricky.json"))
}

fn sentence_text(segments: &[Segment]) -> String {
    segments
        .iter()
        .map(|s| match s {
            Segment::Literal { text } => text.as_str(),
            Segment::Pinyin { han, .. } => han.as_str(),
        })
        .collect()
}

fn first_pinyin_index(segments: &[Segment]) -> usize {
    segments
        .iter()
        .position(|s| matches!(s, Segment::Pinyin { .. }))
        .unwrap_or(0)
}

fn pinyin_total_len(segments: &[Segment]) -> usize {
    segments
        .iter()
        .map(|s| match s {
            Segment::Pinyin { py, .. } => py.chars().count(),
            Segment::Literal { .. } => 0,
        })
        .sum()
}

fn next_pinyin_index(segments: &[Segment], from: usize) -> Option<usize> {
    segments
        .iter()
        .enumerate()
        .skip(from + 1)
        .find_map(|(i, s)| matches!(s, Segment::Pinyin { .. }).then_some(i))
}

impl TypingSession {
    pub fn new_feed() -> Self {
        let target = pick(FEED_PROMPTS).to_string();
        Self {
            mode: PracticeMode::Feed,
            target,
            typed: String::new(),
            segments: Vec::new(),
            active_seg: 0,
            seg_typed: Vec::new(),
            seg_missed: Vec::new(),
            correct: 0,
            total: 0,
            finished: false,
            poop_id: None,
        }
    }

    pub fn new_tricky() -> Self {
        let segments = pick_tricky().to_vec();
        let display = sentence_text(&segments);
        let active_seg = first_pinyin_index(&segments);
        let seg_typed = vec![String::new(); segments.len()];
        Self {
            mode: PracticeMode::Tricky,
            target: display,
            typed: String::new(),
            seg_missed: vec![false; segments.len()],
            segments,
            active_seg,
            seg_typed,
            correct: 0,
            total: 0,
            finished: false,
            poop_id: None,
        }
    }

    pub fn new_clean(poop_id: String) -> Self {
        let target = pick(CLEAN_PROMPTS).to_string();
        Self {
            mode: PracticeMode::Clean,
            target,
            typed: String::new(),
            segments: Vec::new(),
            active_seg: 0,
            seg_typed: Vec::new(),
            seg_missed: Vec::new(),
            correct: 0,
            total: 0,
            finished: false,
            poop_id: Some(poop_id),
        }
    }

    /// 单词即分段：英文占拼音位，中文释义占汉字位。
    pub fn new_words(words: &[&Word]) -> Self {
        let segments: Vec<Segment> = words
            .iter()
            .map(|w| Segment::Pinyin {
                han: w.gloss.clone(),
                py: w.word.clone(),
                focus: true,
                phonetic: Some(w.phonetic.clone()).filter(|p| !p.is_empty()),
            })
            .collect();
        let target = words.iter().map(|w| w.word.as_str()).collect::<Vec<_>>().join(" ");
        Self {
            mode: PracticeMode::Words,
            target,
            typed: String::new(),
            seg_typed: vec![String::new(); segments.len()],
            seg_missed: vec![false; segments.len()],
            segments,
            active_seg: 0,
            correct: 0,
            total: 0,
            finished: false,
            poop_id: None,
        }
    }

    /// (单词, 是否一次没错打完)
    pub fn word_results(&self) -> Vec<(String, bool)> {
        self.segments
            .iter()
            .zip(&self.seg_missed)
            .filter_map(|(s, missed)| match s {
                Segment::Pinyin { py, .. } => Some((py.clone(), !missed)),
                Segment::Literal { .. } => None,
            })
            .collect()
    }

    pub fn view(&self) -> TypingView {
        if self.segments.is_empty() {
            self.plain_view()
        } else {
            self.segment_view()
        }
    }

    fn plain_view(&self) -> TypingView {
        let caret = self.typed.chars().count();
        let accuracy = if self.total == 0 {
            1.0
        } else {
            self.correct as f64 / self.total as f64
        };
        let target_len = self.target.chars().count().max(1);
        let progress = (caret as f64 / target_len as f64).min(1.0);
        let expected_key = self.target.chars().nth(caret).map(|c| {
            if c == ' ' {
                " ".to_string()
            } else {
                c.to_string()
            }
        });
        TypingView {
            mode: self.mode,
            target: self.target.clone(),
            typed: self.typed.clone(),
            caret,
            correct: self.correct,
            total: self.total,
            accuracy,
            progress,
            finished: self.finished,
            expected_key,
            poop_id: self.poop_id.clone(),
            segments: Vec::new(),
            active_anchor: None,
            hint_pinyin: None,
        }
    }

    fn segment_view(&self) -> TypingView {
        let accuracy = if self.total == 0 {
            1.0
        } else {
            self.correct as f64 / self.total as f64
        };
        let done_len: usize = self.seg_typed.iter().map(|t| t.chars().count()).sum();
        let total_py = pinyin_total_len(&self.segments).max(1);
        let progress = (done_len as f64 / total_py as f64).min(1.0);

        let mut expected_key = None;
        let mut hint_pinyin = None;
        let mut segment_views = Vec::new();

        for (i, seg) in self.segments.iter().enumerate() {
            match seg {
                Segment::Literal { text } => {
                    segment_views.push(SegmentView {
                        kind: "literal".into(),
                        text: text.clone(),
                        han: None,
                        py: None,
                        phonetic: None,
                        typed: String::new(),
                        status: "readonly".into(),
                        active: false,
                        focus: false,
                    });
                }
                Segment::Pinyin { han, py, focus, phonetic } => {
                    let t = self.seg_typed[i].clone();
                    let (status, active) = if i < self.active_seg {
                        ("done".into(), false)
                    } else if i == self.active_seg {
                        let status = if self.finished {
                            "done".into()
                        } else {
                            "active".into()
                        };
                        if !self.finished {
                            // 仅易错词展示拼音提示
                            if *focus {
                                hint_pinyin = Some(py.clone());
                            }
                            expected_key = py.chars().nth(t.chars().count()).map(|c| c.to_string());
                        }
                        (status, !self.finished)
                    } else {
                        ("pending".into(), false)
                    };
                    segment_views.push(SegmentView {
                        kind: "pinyin".into(),
                        text: han.clone(),
                        han: Some(han.clone()),
                        py: Some(py.clone()),
                        phonetic: phonetic.clone(),
                        typed: t,
                        status,
                        active,
                        focus: *focus,
                    });
                }
            }
        }

        TypingView {
            mode: self.mode,
            target: self.target.clone(),
            typed: self.seg_typed[self.active_seg].clone(),
            caret: self.seg_typed[self.active_seg].chars().count(),
            correct: self.correct,
            total: self.total,
            accuracy,
            progress,
            finished: self.finished,
            expected_key,
            poop_id: self.poop_id.clone(),
            segments: segment_views,
            active_anchor: Some(self.active_seg),
            hint_pinyin,
        }
    }

    pub fn handle_key(&mut self, key: &str) -> TypingView {
        if self.finished {
            return self.view();
        }
        if self.segments.is_empty() {
            self.handle_plain_key(key);
        } else {
            self.handle_segment_key(key);
        }
        self.view()
    }

    fn handle_plain_key(&mut self, key: &str) {
        if key == "Backspace" {
            if let Some(ch) = self.typed.pop() {
                if self.total > 0 {
                    self.total -= 1;
                }
                let idx = self.typed.chars().count();
                if let Some(expected) = self.target.chars().nth(idx) {
                    if ch == expected && self.correct > 0 {
                        self.correct -= 1;
                    }
                }
            }
            return;
        }

        let input = normalize_key(key);
        if input == '\0' {
            return;
        }
        let idx = self.typed.chars().count();
        if idx >= self.target.chars().count() {
            return;
        }
        let expected = self.target.chars().nth(idx).unwrap();
        self.total += 1;
        if input == expected {
            self.correct += 1;
        }
        self.typed.push(input);
        if self.typed.chars().count() >= self.target.chars().count() {
            self.finished = true;
        }
    }

    fn handle_segment_key(&mut self, key: &str) {
        let Some(Segment::Pinyin { py, .. }) = self.segments.get(self.active_seg).cloned() else {
            self.finished = true;
            return;
        };

        let typed = &mut self.seg_typed[self.active_seg];

        if key == "Backspace" {
            if let Some(ch) = typed.pop() {
                if self.total > 0 {
                    self.total -= 1;
                }
                let idx = typed.chars().count();
                if let Some(expected) = py.chars().nth(idx) {
                    if ch == expected && self.correct > 0 {
                        self.correct -= 1;
                    }
                }
            }
            return;
        }

        let input = normalize_key(key);
        if input == '\0' || input == ' ' {
            return;
        }
        // pinyin practice: lowercase letters only
        let input = input.to_ascii_lowercase();
        if !input.is_ascii_alphabetic() {
            return;
        }

        let idx = typed.chars().count();
        if idx >= py.chars().count() {
            return;
        }
        let expected = py.chars().nth(idx).unwrap();
        self.total += 1;
        if input == expected {
            self.correct += 1;
        } else {
            self.seg_missed[self.active_seg] = true;
        }
        typed.push(input);

        if typed.chars().count() >= py.chars().count() {
            // move to next pinyin anchor
            if let Some(next) = next_pinyin_index(&self.segments, self.active_seg) {
                self.active_seg = next;
            } else {
                self.finished = true;
            }
        }
    }
}

fn normalize_key(key: &str) -> char {
    if key == " " || key == "Space" {
        return ' ';
    }
    let mut chars = key.chars();
    let c = chars.next().unwrap_or('\0');
    if chars.next().is_some() {
        return '\0';
    }
    c
}

fn pick<'a>(list: &'a [&'a str]) -> &'a str {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    list[rng.gen_range(0..list.len())]
}

fn pick_tricky() -> &'static [Segment] {
    use rand::Rng;
    let bank = tricky_bank();
    &bank[rand::thread_rng().gen_range(0..bank.len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tricky_bank_is_valid() {
        let bank = tricky_bank();
        assert!(bank.len() >= 50);
        for segs in bank {
            assert!(segs.iter().any(|s| matches!(s, Segment::Pinyin { focus: true, .. })));
            for s in segs {
                if let Segment::Pinyin { han, py, .. } = s {
                    assert!(!py.is_empty() && py.bytes().all(|b| b.is_ascii_lowercase()), "{han}={py}");
                }
            }
        }
    }
}
