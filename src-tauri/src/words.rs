//! 每日单词：四级词书 + 莱特纳卡片盒复习调度。
use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{Duration, Local, NaiveDate};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

const BANK_JSON: &str = include_str!("../../assets/lessons/en-cet4.json");
pub const WORDS_PER_PASSAGE: usize = 1;
pub const DAILY_NEW: u32 = 20;
/// 各等级的复习间隔（天）；打错回到 0 级，当天再练
const INTERVALS: [i64; 7] = [0, 1, 2, 4, 7, 15, 30];

#[derive(Debug, Deserialize)]
pub struct Word {
    pub word: String,
    pub gloss: String,
}

/// 词书按词频排序，新词按这个顺序学
fn bank() -> &'static [Word] {
    static BANK: OnceLock<Vec<Word>> = OnceLock::new();
    BANK.get_or_init(|| serde_json::from_str(BANK_JSON).expect("invalid en-cet4.json"))
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub level: u8,
    pub due: NaiveDate,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordProgress {
    #[serde(default)]
    pub cards: HashMap<String, Card>,
    #[serde(default)]
    pub new_day: Option<NaiveDate>,
    #[serde(default)]
    pub new_today: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordStats {
    pub new_today: u32,
    pub daily_new: u32,
    pub due: usize,
    pub learned: usize,
    pub total: usize,
}

impl WordProgress {
    fn new_count(&self, today: NaiveDate) -> u32 {
        if self.new_day == Some(today) {
            self.new_today
        } else {
            0
        }
    }

    /// 取词顺序：到期复习 → 今日新词额度 → 提前复习 → 超额新词。
    pub fn pick_passage(&self) -> Vec<&'static Word> {
        let today = today();
        let mut learned: Vec<(&Word, Card)> = bank()
            .iter()
            .filter_map(|w| self.cards.get(&w.word).map(|c| (w, *c)))
            .collect();
        learned.sort_by_key(|(_, c)| (c.due, c.level));
        let (due, later) = learned.split_at(learned.partition_point(|(_, c)| c.due <= today));

        let fresh: Vec<&Word> = bank()
            .iter()
            .filter(|w| !self.cards.contains_key(&w.word))
            .collect();
        let quota = (DAILY_NEW.saturating_sub(self.new_count(today)) as usize).min(fresh.len());

        let mut picked: Vec<&Word> = due
            .iter()
            .map(|(w, _)| *w)
            .chain(fresh[..quota].iter().copied())
            .chain(later.iter().map(|(w, _)| *w))
            .chain(fresh[quota..].iter().copied())
            .take(WORDS_PER_PASSAGE)
            .collect();
        picked.shuffle(&mut rand::thread_rng());
        picked
    }

    /// 打对升一级，打错回 0 级；未到期的提前复习打对不升级。
    pub fn grade(&mut self, word: &str, ok: bool) {
        let today = today();
        let card = self.cards.get(word).copied();
        if card.is_none() {
            self.new_today = self.new_count(today) + 1;
            self.new_day = Some(today);
        }
        let level = match (card, ok) {
            (Some(c), true) if c.due > today => return,
            (Some(c), true) => (c.level + 1).min(INTERVALS.len() as u8 - 1),
            (None, true) => 1,
            (_, false) => 0,
        };
        let due = today + Duration::days(INTERVALS[level as usize]);
        self.cards.insert(word.to_string(), Card { level, due });
    }

    pub fn stats(&self) -> WordStats {
        let today = today();
        WordStats {
            new_today: self.new_count(today),
            daily_new: DAILY_NEW,
            due: self.cards.values().filter(|c| c.due <= today).count(),
            learned: self.cards.len(),
            total: bank().len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_passage_is_new_words() {
        let p = WordProgress::default();
        let words = p.pick_passage();
        assert_eq!(words.len(), WORDS_PER_PASSAGE);
        assert!(words.iter().all(|w| !w.gloss.is_empty()));
    }

    #[test]
    fn wrong_word_comes_back_today() {
        let mut p = WordProgress::default();
        let first = &bank()[0].word;
        p.grade(first, false);
        assert_eq!(p.stats().due, 1);
        assert!(p.pick_passage().iter().any(|w| &w.word == first));
    }

    #[test]
    fn correct_word_levels_up_and_counts_new() {
        let mut p = WordProgress::default();
        p.grade("state", true);
        let card = p.cards["state"];
        assert_eq!(card.level, 1);
        assert_eq!(card.due, today() + Duration::days(1));
        assert_eq!(p.stats().new_today, 1);
        p.grade("state", true);
        assert_eq!(p.cards["state"].level, 1, "not due yet, no level up");
    }
}
