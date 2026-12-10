use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const FOOD_CAPACITY: u32 = 20;
pub const DAILY_FOOD_CAP: u32 = 8;
pub const FOOD_PER_SEGMENT: u32 = 1;
pub const ACCURACY_THRESHOLD: f64 = 0.90;
pub const POOP_SOFT_CAP: usize = 3;

const EAT_MIN_SECS: i64 = 45;
const EAT_MAX_SECS: i64 = 120;
const POOP_MIN_SECS: i64 = 60;
const POOP_MAX_SECS: i64 = 180;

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
    pub food: u32,
    pub food_earned_today: u32,
    pub food_day: String,
    pub poops: Vec<Poop>,
    pub mood: Mood,
    pub last_tick_at: DateTime<Utc>,
    pub next_eat_at: DateTime<Utc>,
    pub next_poop_at: DateTime<Utc>,
    pub anim: String,
}

impl Default for PetState {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            food: 5,
            food_earned_today: 0,
            food_day: today_key(now),
            poops: Vec::new(),
            mood: Mood::Happy,
            last_tick_at: now,
            next_eat_at: now + Duration::seconds(rand_range(EAT_MIN_SECS, EAT_MAX_SECS)),
            next_poop_at: now + Duration::seconds(rand_range(POOP_MIN_SECS, POOP_MAX_SECS)),
            anim: "idle".into(),
        }
    }
}

fn today_key(now: DateTime<Utc>) -> String {
    now.format("%Y-%m-%d").to_string()
}

fn rand_range(min: i64, max: i64) -> i64 {
    let mut rng = rand::thread_rng();
    rng.gen_range(min..=max)
}

impl PetState {
    pub fn refresh_day(&mut self, now: DateTime<Utc>) {
        let key = today_key(now);
        if self.food_day != key {
            self.food_day = key;
            self.food_earned_today = 0;
        }
    }

    pub fn recompute_mood(&mut self) {
        if self.poops.len() >= POOP_SOFT_CAP {
            self.mood = Mood::Dirty;
        } else if self.food == 0 {
            self.mood = Mood::Hungry;
        } else if self.food <= 2 {
            self.mood = Mood::Sleepy;
        } else {
            self.mood = Mood::Happy;
        }
        if self.anim != "eat" && self.anim != "poop" {
            self.anim = match self.mood {
                Mood::Dirty => "dirty".into(),
                Mood::Hungry => "hungry".into(),
                _ => "idle".into(),
            };
        }
    }

    pub fn catch_up_and_tick(&mut self, now: DateTime<Utc>) {
        self.refresh_day(now);
        // Mild offline catch-up: simulate discrete events until now, capped.
        let mut guard = 0;
        while guard < 40 {
            guard += 1;
            let mut progressed = false;
            if now >= self.next_eat_at {
                self.try_eat(self.next_eat_at);
                progressed = true;
            }
            if now >= self.next_poop_at {
                self.try_poop(self.next_poop_at);
                progressed = true;
            }
            if !progressed {
                break;
            }
        }
        self.last_tick_at = now;
        self.recompute_mood();
    }

    fn schedule_eat(&mut self, from: DateTime<Utc>) {
        self.next_eat_at = from + Duration::seconds(rand_range(EAT_MIN_SECS, EAT_MAX_SECS));
    }

    fn schedule_poop(&mut self, from: DateTime<Utc>) {
        self.next_poop_at = from + Duration::seconds(rand_range(POOP_MIN_SECS, POOP_MAX_SECS));
    }

    fn try_eat(&mut self, at: DateTime<Utc>) {
        if self.food > 0 {
            self.food -= 1;
            self.anim = "eat".into();
        }
        self.schedule_eat(at);
    }

    fn try_poop(&mut self, at: DateTime<Utc>) {
        if self.poops.len() < POOP_SOFT_CAP {
            self.poops.push(Poop {
                id: Uuid::new_v4().to_string(),
                created_at: at,
            });
            self.anim = "poop".into();
        }
        self.schedule_poop(at);
    }

    pub fn grant_food_from_segment(&mut self, accuracy: f64) -> GrantResult {
        let now = Utc::now();
        self.refresh_day(now);
        if accuracy + f64::EPSILON < ACCURACY_THRESHOLD {
            return GrantResult {
                granted: 0,
                reason: "accuracy_below_threshold".into(),
                food: self.food,
                food_earned_today: self.food_earned_today,
            };
        }
        if self.food_earned_today >= DAILY_FOOD_CAP {
            return GrantResult {
                granted: 0,
                reason: "daily_cap".into(),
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
        let room = (FOOD_CAPACITY - self.food).min(DAILY_FOOD_CAP - self.food_earned_today);
        let add = FOOD_PER_SEGMENT.min(room);
        self.food += add;
        self.food_earned_today += add;
        self.recompute_mood();
        GrantResult {
            granted: add,
            reason: "ok".into(),
            food: self.food,
            food_earned_today: self.food_earned_today,
        }
    }

    pub fn clear_poop(&mut self, poop_id: &str) -> bool {
        let before = self.poops.len();
        self.poops.retain(|p| p.id != poop_id);
        let cleared = self.poops.len() < before;
        if cleared {
            self.recompute_mood();
        }
        cleared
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
    pub poops: Vec<Poop>,
    pub poop_soft_cap: usize,
    pub mood: Mood,
    pub anim: String,
    pub accuracy_threshold: f64,
}
