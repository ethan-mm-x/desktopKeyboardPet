use chrono::{DateTime, Local, Timelike, Utc};
use serde::{Deserialize, Serialize};

use crate::words::WordStats;

pub const ACCURACY_THRESHOLD: f64 = 0.90;
/// Legacy fields kept so older frontends and saves still deserialize.
pub const FOOD_CAPACITY: u32 = 12;
pub const DAILY_FOOD_CAP: u32 = 99;
pub const WORDS_PER_GRASS: u32 = 10;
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
    /// Ignored leftover from the old grass loop. Kept so old saves still load.
    #[serde(default)]
    pub food: u32,
    #[serde(default)]
    pub food_earned_today: u32,
    #[serde(default)]
    pub food_day: String,
    #[serde(default)]
    pub words_progress: u32,
    #[serde(default)]
    pub poops: Vec<Poop>,
    pub mood: Mood,
    pub last_tick_at: DateTime<Utc>,
    #[serde(default = "default_next_eat")]
    pub next_eat_at: DateTime<Utc>,
    #[serde(default = "default_next_poop")]
    pub next_poop_at: DateTime<Utc>,
    pub anim: String,
    /// Bumps when a practice segment finishes at or above the accuracy bar.
    #[serde(default)]
    pub cheer: u32,
    /// Bumps when a practice segment finishes below the accuracy bar.
    #[serde(default)]
    pub sigh: u32,
}

fn default_next_eat() -> DateTime<Utc> {
    Utc::now()
}

fn default_next_poop() -> DateTime<Utc> {
    Utc::now()
}

impl Default for PetState {
    fn default() -> Self {
        let now = Utc::now();
        let mut pet = Self {
            food: 0,
            food_earned_today: 0,
            food_day: String::new(),
            words_progress: 0,
            poops: Vec::new(),
            mood: Mood::Happy,
            last_tick_at: now,
            next_eat_at: now,
            next_poop_at: now,
            anim: "idle".into(),
            cheer: 0,
            sigh: 0,
        };
        pet.recompute_mood(now);
        pet
    }
}

impl PetState {
    pub fn recompute_mood(&mut self, now: DateTime<Utc>) {
        let hour = now.with_timezone(&Local).hour();
        self.mood = if hour >= 23 || hour < 7 {
            Mood::Sleepy
        } else {
            Mood::Happy
        };
        self.anim = "idle".into();
    }

    pub fn catch_up_and_tick(&mut self, now: DateTime<Utc>) {
        if !self.poops.is_empty() {
            self.poops.clear();
        }
        self.last_tick_at = now;
        self.recompute_mood(now);
    }

    /// Practice no longer grants grass. Accuracy decides whether the pet cheers or sighs.
    pub fn settle_practice(&mut self, accuracy: f64) -> GrantResult {
        if accuracy + f64::EPSILON < ACCURACY_THRESHOLD {
            self.sigh = self.sigh.saturating_add(1);
            return GrantResult {
                granted: 0,
                reason: "accuracy_below_threshold".into(),
            };
        }
        self.cheer = self.cheer.saturating_add(1);
        GrantResult {
            granted: 0,
            reason: "ok".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantResult {
    pub granted: u32,
    pub reason: String,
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
    pub practicing: bool,
    pub word_stats: WordStats,
    pub cheer: u32,
    pub sigh: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn old_save_without_cheer_still_loads() {
        let raw = r#"{
            "food": 4,
            "mood": "hungry",
            "lastTickAt": "2026-01-01T00:00:00Z",
            "nextEatAt": "2026-01-01T02:00:00Z",
            "anim": "hungry"
        }"#;
        let pet: PetState = serde_json::from_str(raw).unwrap();
        assert_eq!(pet.food, 4);
        assert_eq!(pet.cheer, 0);
        assert_eq!(pet.sigh, 0);
    }

    #[test]
    fn night_is_sleepy_and_day_is_not() {
        let mut pet = PetState::default();
        let night = Local.with_ymd_and_hms(2026, 12, 16, 23, 30, 0).unwrap();
        pet.recompute_mood(night.with_timezone(&Utc));
        assert_eq!(pet.mood, Mood::Sleepy);

        let day = Local.with_ymd_and_hms(2026, 12, 16, 15, 0, 0).unwrap();
        pet.recompute_mood(day.with_timezone(&Utc));
        assert_eq!(pet.mood, Mood::Happy);
    }

    #[test]
    fn practice_cheers_only_when_accurate() {
        let mut pet = PetState::default();
        let low = pet.settle_practice(0.5);
        assert_eq!(low.reason, "accuracy_below_threshold");
        assert_eq!(pet.cheer, 0);
        let ok = pet.settle_practice(0.95);
        assert_eq!(ok.reason, "ok");
        assert_eq!(pet.cheer, 1);
        assert_eq!(pet.food, 0);
    }

    #[test]
    fn practice_sighs_only_when_inaccurate() {
        let mut pet = PetState::default();
        let low = pet.settle_practice(0.5);
        assert_eq!(low.reason, "accuracy_below_threshold");
        assert_eq!(pet.sigh, 1);
        assert_eq!(pet.cheer, 0);
        let ok = pet.settle_practice(0.95);
        assert_eq!(ok.reason, "ok");
        assert_eq!(pet.cheer, 1);
        assert_eq!(pet.sigh, 1);
    }
}
