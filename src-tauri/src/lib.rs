mod pet;
mod save;
mod typing;
mod window_ctrl;
mod words;

use chrono::Utc;
use pet::{
    ACCURACY_THRESHOLD, DAILY_FOOD_CAP, FOOD_CAPACITY, POOP_SOFT_CAP, WORDS_PER_GRASS,
    PetSnapshot, PetState, count_words,
};
use save::SaveData;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use typing::{PracticeMode, TypingSession, TypingView};
use words::WordProgress;

pub struct AppState {
    pub data_dir: PathBuf,
    pub pet: PetState,
    pub words: WordProgress,
    pub session: Option<TypingSession>,
}

impl AppState {
    fn snapshot(&self) -> PetSnapshot {
        PetSnapshot {
            food: self.pet.food,
            food_capacity: FOOD_CAPACITY,
            food_earned_today: self.pet.food_earned_today,
            daily_food_cap: DAILY_FOOD_CAP,
            words_progress: self.pet.words_progress,
            words_per_grass: WORDS_PER_GRASS,
            poops: Vec::new(),
            poop_soft_cap: POOP_SOFT_CAP,
            mood: self.pet.mood.clone(),
            anim: self.pet.anim.clone(),
            accuracy_threshold: ACCURACY_THRESHOLD,
            practicing: self.session.is_some(),
            word_stats: self.words.stats(),
        }
    }

    fn persist(&self) -> Result<(), String> {
        save::persist(
            &self.data_dir,
            &SaveData {
                pet: self.pet.clone(),
                words: self.words.clone(),
            },
        )
    }

    fn fresh_session(&self, mode: PracticeMode) -> TypingSession {
        match mode {
            PracticeMode::Feed => TypingSession::new_feed(),
            PracticeMode::Tricky => TypingSession::new_tricky(),
            PracticeMode::Words => {
                let recent: Vec<String> = self
                    .session
                    .iter()
                    .flat_map(|s| s.word_results())
                    .map(|(w, _)| w)
                    .collect();
                TypingSession::new_words(&self.words.pick_passage(&recent))
            }
            PracticeMode::Clean => TypingSession::new_clean(
                self.session
                    .as_ref()
                    .and_then(|s| s.poop_id.clone())
                    .unwrap_or_default(),
            ),
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PracticeStart {
    session: TypingView,
    pet: PetSnapshot,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct KeyResult {
    session: TypingView,
    pet: PetSnapshot,
    granted: u32,
    cleared: bool,
    grant_reason: Option<String>,
}

fn with_state<R>(
    state: &State<'_, Mutex<AppState>>,
    f: impl FnOnce(&mut AppState) -> Result<R, String>,
) -> Result<R, String> {
    let mut guard = state.lock().map_err(|_| "state lock poisoned".to_string())?;
    f(&mut guard)
}

fn emit_pet(app: &AppHandle, pet: &PetSnapshot) {
    let _ = app.emit("pet-updated", pet);
}

#[tauri::command]
fn get_pet_state(app: AppHandle, state: State<'_, Mutex<AppState>>) -> Result<PetSnapshot, String> {
    with_state(&state, |s| {
        s.pet.catch_up_and_tick(Utc::now());
        let _ = s.persist();
        let snap = s.snapshot();
        emit_pet(&app, &snap);
        Ok(snap)
    })
}

#[tauri::command]
fn tick_pet(app: AppHandle, state: State<'_, Mutex<AppState>>) -> Result<PetSnapshot, String> {
    with_state(&state, |s| {
        // "eat" lasts one tick; recompute_mood never overwrites it by itself
        if s.pet.anim == "eat" {
            s.pet.anim.clear();
            s.pet.recompute_mood();
        }
        s.pet.catch_up_and_tick(Utc::now());
        let _ = s.persist();
        let snap = s.snapshot();
        emit_pet(&app, &snap);
        Ok(snap)
    })
}

#[tauri::command]
fn enter_feed_practice(
    app: AppHandle,
    state: State<'_, Mutex<AppState>>,
) -> Result<PracticeStart, String> {
    let start = with_state(&state, |s| {
        s.pet.catch_up_and_tick(Utc::now());
        s.session = Some(TypingSession::new_feed());
        Ok(PracticeStart {
            session: s.session.as_ref().unwrap().view(),
            pet: s.snapshot(),
        })
    })?;
    window_ctrl::show_practice(&app)?;
    emit_pet(&app, &start.pet);
    let _ = app.emit("practice-started", &start);
    Ok(start)
}

#[tauri::command]
fn enter_clean_practice(
    app: AppHandle,
    state: State<'_, Mutex<AppState>>,
    poop_id: String,
) -> Result<PracticeStart, String> {
    let start = with_state(&state, |s| {
        s.pet.catch_up_and_tick(Utc::now());
        if !s.pet.poops.iter().any(|p| p.id == poop_id) {
            return Err("poop not found".into());
        }
        s.session = Some(TypingSession::new_clean(poop_id));
        Ok(PracticeStart {
            session: s.session.as_ref().unwrap().view(),
            pet: s.snapshot(),
        })
    })?;
    window_ctrl::show_practice(&app)?;
    emit_pet(&app, &start.pet);
    let _ = app.emit("practice-started", &start);
    Ok(start)
}

#[tauri::command]
fn next_feed_segment(state: State<'_, Mutex<AppState>>) -> Result<PracticeStart, String> {
    // Keep name for compatibility; advances within the current bank.
    with_state(&state, |s| {
        let mode = s.session.as_ref().map_or(PracticeMode::Feed, |cur| cur.mode);
        s.session = Some(s.fresh_session(mode));
        Ok(PracticeStart {
            session: s.session.as_ref().unwrap().view(),
            pet: s.snapshot(),
        })
    })
}

#[tauri::command]
fn switch_practice_bank(
    state: State<'_, Mutex<AppState>>,
    bank: String,
) -> Result<PracticeStart, String> {
    with_state(&state, |s| {
        let mode = match bank.as_str() {
            "tricky" => PracticeMode::Tricky,
            "daily" | "feed" => PracticeMode::Feed,
            "words" => PracticeMode::Words,
            other => return Err(format!("unknown bank: {other}")),
        };
        s.session = Some(s.fresh_session(mode));
        Ok(PracticeStart {
            session: s.session.as_ref().unwrap().view(),
            pet: s.snapshot(),
        })
    })
}

#[tauri::command]
fn typing_key(
    app: AppHandle,
    state: State<'_, Mutex<AppState>>,
    key: String,
) -> Result<KeyResult, String> {
    let result = with_state(&state, |s| {
        let Some(session) = s.session.as_mut() else {
            return Err("no active session".into());
        };
        let was_finished = session.finished;
        let view = session.handle_key(&key);
        let mut granted = 0u32;
        let cleared = false;
        let mut grant_reason = None;

        if view.finished && !was_finished {
            if session.mode == PracticeMode::Words {
                for (word, ok) in session.word_results() {
                    s.words.grade(&word, ok);
                }
            }
            match session.mode {
                PracticeMode::Feed | PracticeMode::Tricky | PracticeMode::Words => {
                    let words = count_words(&view.target);
                    let grant = s.pet.grant_grass_from_words(view.accuracy, words);
                    granted = grant.granted;
                    grant_reason = Some(grant.reason);
                }
                PracticeMode::Clean => {
                    // Poop cleaning removed; clean mode no longer grants or clears.
                    grant_reason = Some("clean_disabled".into());
                }
            }
            let _ = s.persist();
        }

        Ok(KeyResult {
            session: view,
            pet: s.snapshot(),
            granted,
            cleared,
            grant_reason,
        })
    })?;
    emit_pet(&app, &result.pet);
    Ok(result)
}

#[tauri::command]
fn exit_practice(app: AppHandle, state: State<'_, Mutex<AppState>>) -> Result<PetSnapshot, String> {
    let snap = with_state(&state, |s| {
        s.session = None;
        s.pet.catch_up_and_tick(Utc::now());
        let _ = s.persist();
        Ok(s.snapshot())
    })?;
    window_ctrl::hide_practice(&app)?;
    emit_pet(&app, &snap);
    Ok(snap)
}

#[tauri::command]
fn get_session(state: State<'_, Mutex<AppState>>) -> Result<Option<TypingView>, String> {
    with_state(&state, |s| Ok(s.session.as_ref().map(|x| x.view())))
}

#[tauri::command]
fn pet_cursor(app: AppHandle) -> Result<(f64, f64), String> {
    window_ctrl::pet_cursor(&app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".").join("data"));
            let _ = std::fs::create_dir_all(&data_dir);
            let mut saved = save::load(&data_dir);
            saved.pet.catch_up_and_tick(Utc::now());
            let _ = save::persist(&data_dir, &saved);

            app.manage(Mutex::new(AppState {
                data_dir,
                pet: saved.pet,
                words: saved.words,
                session: None,
            }));

            let _ = window_ctrl::ensure_pet_window(&app.handle());
            let _ = window_ctrl::hide_practice(&app.handle());

            let handle = app.handle().clone();
            if let Some(practice) = app.get_webview_window("practice") {
                practice.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let state = handle.state::<Mutex<AppState>>();
                        if let Ok(mut guard) = state.lock() {
                            guard.session = None;
                            guard.pet.catch_up_and_tick(Utc::now());
                            let _ = guard.persist();
                            let snap = guard.snapshot();
                            drop(guard);
                            emit_pet(&handle, &snap);
                        }
                        let _ = window_ctrl::hide_practice(&handle);
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_pet_state,
            tick_pet,
            enter_feed_practice,
            enter_clean_practice,
            next_feed_segment,
            switch_practice_bank,
            typing_key,
            exit_practice,
            get_session,
            pet_cursor,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
