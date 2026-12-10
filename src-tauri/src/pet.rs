use chrono::{DateTime, Duration, Local, Utc};
use serde::{Deserialize, Serialize};

use crate::words::WordStats;

/// Max stacked grass blades shown beside the pet.
pub const FOOD_CAPACITY: u32 = 12;
/// Kept for snapshot compatibility; grass earning no longer uses a daily cap.
pub const DAILY_FOOD_CAP: u32 = 99;
pub const WORDS_PER_GRASS: u32 = 10;
pub const ACCURACY_THRESHOLD: f64 = 0.90;
/// Fixed: one grass eaten every 2 hours.
pub const EAT_INTERVAL_SECS: i64 = 2 * 60 * 60;
/// Legacy soft-cap field kept in snapshot for older frontends.
pub const POOP_SOFT_CAP: usize = 0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Mood {
    Happy,
    Hungry,
    Dirty,
    Sleepy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Poop {
    pub id: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetState {
    /// Grass count (food).
    pub food: u32,
    #[serde(default)]
    pub food_earned_today: u32,
    #[serde(default)]
    pub food_day: String,
    /// Progress toward next grass: every 10 typed words → +1 grass.
    #[serde(default)]
    pub words_progress: u32,
    #[serde(default)]
    pub poops: Vec<Poop>,
    pub mood: Mood,
    pub last_tick_at: DateTime<Utc>,
    pub next_eat_at: DateTime<Utc>,
    /// Unused; kept so old save files still deserialize.
    #[serde(default = "default_next_poop")]
    pub next_poop_at: DateTime<Utc>,
    pub anim: String,
}

fn default_next_poop() -> DateTime<Utc> {
    Utc::now() + Duration::hours(24)
}

impl Default for PetState {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            food: 0,
            food_earned_today: 0,
            food_day: today_key(now),
            words_progress: 0,
            poops: Vec::new(),
            mood: Mood::Hungry,
            last_tick_at: now,
            next_eat_at: now + Duration::seconds(EAT_INTERVAL_SECS),
            next_poop_at: default_next_poop(),
            anim: "hungry".into(),
        }
    }
}

fn today_key(now: DateTime<Utc>) -> String {
    now.with_timezone(&Local).format("%Y-%m-%d").to_string()
}

impl PetState {
    pub fn refresh_day(&mut self, now: DateTime<Utc>) {
        let key = today_key(now);
        if self.food_day != key {
            // Next morning: overnight the pet finished all grass.
            self.food_day = key;
            self.food = 0;
            self.food_earned_today = 0;
            self.words_progress = 0;
            self.poops.clear();
            self.next_eat_at = now + Duration::seconds(EAT_INTERVAL_SECS);
        }
    }

    pub fn recompute_mood(&mut self) {
        if self.food == 0 {
            self.mood = Mood::Hungry;
        } else if self.food <= 2 {
            self.mood = Mood::Sleepy;
        } else {
            self.mood = Mood::Happy;
        }
        if self.anim != "eat" {
            self.anim = match self.mood {
                Mood::Hungry => "hungry".into(),
                _ => "idle".into(),
            };
        }
    }

    pub fn catch_up_and_tick(&mut self, now: DateTime<Utc>) {
        self.refresh_day(now);
        // Drop any leftover poops from older saves.
        if !self.poops.is_empty() {
            self.poops.clear();
        }
        let mut guard = 0;
        while guard < 48 {
            guard += 1;
            if now >= self.next_eat_at {
                self.try_eat(self.next_eat_at);
            } else {
                break;
            }
        }
        self.last_tick_at = now;
        self.recompute_mood();
    }

    fn schedule_eat(&mut self, from: DateTime<Utc>) {
        self.next_eat_at = from + Duration::seconds(EAT_INTERVAL_SECS);
    }

    fn try_eat(&mut self, at: DateTime<Utc>) {
        if self.food > 0 {
            self.food -= 1;
            self.anim = "eat".into();
        }
        self.schedule_eat(at);
    }

    /// After a practice segment finishes: bank typed words; every 10 → +1 grass.
    pub fn grant_grass_from_words(&mut self, accuracy: f64, words: u32) -> GrantResult {
        let now = Utc::now();
        self.refresh_day(now);
        if words == 0 {
            return GrantResult {
                granted: 0,
                reason: "no_words".into(),
                food: self.food,
                food_earned_today: self.food_earned_today,
            };
        }
        if accuracy + f64::EPSILON < ACCURACY_THRESHOLD {
            return GrantResult {
                granted: 0,
                reason: "accuracy_below_threshold".into(),
                food: self.food,
                food_earned_today: self.food_earned_today,
            };
        }
        if self.food >= FOOD_CAPACITY {
            return GrantResult {
                granted: 0,
                reason: "capacity".into(),
                food: self.food,
                food_earned_today: self.food_earned_today,
            };
        }

        self.words_progress = self.words_progress.saturating_add(words);
        let mut granted = 0u32;
        while self.words_progress >= WORDS_PER_GRASS && self.food < FOOD_CAPACITY {
            self.words_progress -= WORDS_PER_GRASS;
            self.food += 1;
            self.food_earned_today = self.food_earned_today.saturating_add(1);
            granted += 1;
        }
        if granted > 0 {
            self.recompute_mood();
        }
        GrantResult {
            granted,
            reason: if granted > 0 {
                "ok".into()
            } else {
                "progress".into()
            },
            food: self.food,
            food_earned_today: self.food_earned_today,
        }
    }

    /// Compatibility alias for older call sites.
    pub fn grant_food_from_segment(&mut self, accuracy: f64) -> GrantResult {
        self.grant_grass_from_words(accuracy, 1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantResult {
    pub granted: u32,
    pub reason: String,
    pub food: u32,
    pub food_earned_today: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetSnapshot {
    pub food: u32,
    pub food_capacity: u32,
    pub food_earned_today: u32,
    pub daily_food_cap: u32,
    pub words_progress: u32,
    pub words_per_grass: u32,
    pub poops: Vec<Poop>,
    pub poop_soft_cap: usize,
    pub mood: Mood,
    pub anim: String,
    pub accuracy_threshold: f64,
    /// True while a typing practice session is open.
    pub practicing: bool,
    pub word_stats: WordStats,
}

pub fn count_words(text: &str) -> u32 {
    text.split_whitespace()
        .filter(|w| !w.is_empty())
        .count()
        .max(1) as u32
}
