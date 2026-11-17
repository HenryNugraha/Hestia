#[derive(Clone, Copy, PartialEq, Eq)]
enum UpdateStarter {
    User,
    Hestia,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkedUpdateCheck {
    WithinCooldown,
    Hourly,
    Forced,
}

impl LinkedUpdateCheck {
    fn ignores_cooldown(self) -> bool {
        self != Self::WithinCooldown
    }
}

struct InstallWaitingForGame {
    game_id: String,
    title: String,
    archive: PathBuf,
}

#[derive(Default)]
struct HourlyUpdateCheck {
    next_check_at: HashMap<String, f64>,
}

impl HourlyUpdateCheck {
    const INTERVAL_SECS: f64 = 3600.0;

    fn seconds_until_due(&mut self, game_id: &str, now: f64) -> f64 {
        let due_at = *self
            .next_check_at
            .entry(game_id.to_string())
            .or_insert(now + Self::INTERVAL_SECS);
        (due_at - now).max(0.0)
    }

    fn full_check_went_online(&mut self, game_ids: impl IntoIterator<Item = String>, now: f64) {
        for game_id in game_ids {
            self.next_check_at
                .insert(game_id, now + Self::INTERVAL_SECS);
        }
    }
}

fn install_waits_for_game(
    started_by_hestia: bool,
    target_status: Option<&ModStatus>,
    game_running: impl FnOnce() -> bool,
) -> bool {
    started_by_hestia && target_status == Some(&ModStatus::Active) && game_running()
}

fn mod_ids_live_in_game(mods: &[ModEntry], mod_ids: &[String]) -> Vec<String> {
    mods.iter()
        .filter(|entry| mod_ids.contains(&entry.id) && entry.status == ModStatus::Active)
        .map(|entry| entry.id.clone())
        .collect()
}

impl HestiaApp {
    fn poll_hourly_update_check(&mut self, ctx: &egui::Context) {
        const BUSY_RETRY: Duration = Duration::from_secs(15);

        let Some(game_id) = self.selected_game().map(|game| game.definition.id.clone()) else {
            return;
        };
        let wait_secs = self
            .hourly_update_check
            .seconds_until_due(&game_id, logic_time());
        if wait_secs > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(wait_secs));
            return;
        }
        if self.update_check_inflight
            || self.refresh_inflight
            || self.folder_batch_job.is_some()
            || self.folder_batch_game_busy(&game_id)
            || self.profile_operation_locks_app()
        {
            ctx.request_repaint_after(BUSY_RETRY);
            return;
        }
        self.queue_update_check_for_linked_mods_internal(Some(&game_id), LinkedUpdateCheck::Hourly);
    }

    fn install_target_mod_id(&self, task_id: u64) -> Option<&str> {
        self.pending_browse_install_meta
            .get(&task_id)
            .and_then(|meta| meta.update_target_mod_id.as_deref())
            .or_else(|| {
                self.frameworks
                    .downloads
                    .get(&task_id)
                    .and_then(|download| download.mod_id.as_deref())
            })
    }

    fn mod_is_on(&self, mod_id: Option<&str>) -> bool {
        mod_id.is_some_and(|mod_id| {
            self.state
                .mods
                .iter()
                .any(|entry| entry.id == mod_id && entry.status == ModStatus::Active)
        })
    }

    fn update_waits_for_running_game(&self, task_ids: &[u64], target_mod_id: Option<&str>) -> bool {
        let target = target_mod_id
            .and_then(|mod_id| self.state.mods.iter().find(|entry| entry.id == mod_id));
        install_waits_for_game(
            task_ids
                .iter()
                .any(|task_id| self.installs_started_by_hestia.contains(task_id)),
            target.map(|entry| &entry.status),
            || {
                target
                    .and_then(|entry| self.game_for_mod(entry))
                    .is_some_and(|game| self.game_process_running(&game))
            },
        )
    }

    fn hold_install_until_game_closes(
        &mut self,
        task_id: u64,
        game_id: &str,
        title: &str,
        archive: &Path,
    ) -> bool {
        if !self.update_waits_for_running_game(&[task_id], self.install_target_mod_id(task_id)) {
            return false;
        }
        self.installs_waiting_for_game.insert(
            task_id,
            InstallWaitingForGame {
                game_id: game_id.to_string(),
                title: title.to_string(),
                archive: archive.to_path_buf(),
            },
        );
        self.update_task_status(task_id, TaskStatus::Queued);
        true
    }

    fn thalia_bundle_waits_for_running_game(&self, index: usize) -> bool {
        let bundle = &self.thalia_install_bundles[index];
        self.update_waits_for_running_game(
            &bundle.members,
            bundle.target.as_ref().map(|(mod_id, _)| mod_id.as_str()),
        )
    }

    fn release_installs_waiting_for_game(&mut self, ctx: &egui::Context) {
        const GAME_CLOSED_POLL: Duration = Duration::from_secs(1);

        let waiting_games: std::collections::BTreeSet<String> = self
            .installs_waiting_for_game
            .values()
            .map(|waiting| waiting.game_id.clone())
            .chain(
                self.thalia_install_bundles
                    .iter()
                    .filter(|bundle| bundle.waiting_for_game)
                    .map(|bundle| bundle.game_id.clone()),
            )
            .collect();
        if waiting_games.is_empty() {
            return;
        }
        let mut running_games = HashSet::new();
        for game_id in waiting_games {
            let game = self
                .state
                .games
                .iter()
                .find(|game| game.definition.id == game_id)
                .cloned();
            if game.is_some_and(|game| self.game_process_running_cached(&game, ctx, GAME_CLOSED_POLL))
            {
                running_games.insert(game_id);
            }
        }
        let ready_tasks: Vec<u64> = self
            .installs_waiting_for_game
            .iter()
            .filter(|(task_id, waiting)| {
                !running_games.contains(&waiting.game_id)
                    || !self.mod_is_on(self.install_target_mod_id(**task_id))
            })
            .map(|(task_id, _)| *task_id)
            .collect();
        for task_id in ready_tasks {
            self.install_waiting_download(task_id);
        }
        let ready_bundles: Vec<u64> = self
            .thalia_install_bundles
            .iter()
            .filter(|bundle| {
                bundle.waiting_for_game
                    && (!running_games.contains(&bundle.game_id)
                        || !self.mod_is_on(
                            bundle.target.as_ref().map(|(mod_id, _)| mod_id.as_str()),
                        ))
            })
            .map(|bundle| bundle.key)
            .collect();
        for key in ready_bundles {
            self.install_waiting_thalia_bundle(key);
        }
    }

    fn install_waiting_download(&mut self, task_id: u64) {
        let Some(waiting) = self.installs_waiting_for_game.remove(&task_id) else {
            return;
        };
        self.update_task_status(task_id, TaskStatus::Installing);
        self.enqueue_install_source_for_existing_task(
            task_id,
            waiting.game_id,
            waiting.title,
            ImportSource::Archive(waiting.archive),
        );
    }

    fn install_waiting_thalia_bundle(&mut self, key: u64) {
        let Some(index) = self
            .thalia_install_bundles
            .iter()
            .position(|bundle| bundle.key == key && bundle.waiting_for_game)
        else {
            return;
        };
        self.thalia_install_bundles[index].waiting_for_game = false;
        self.start_thalia_bundle_prepare(index);
    }

    fn waiting_thalia_bundle_of_task(&self, task_id: u64) -> Option<u64> {
        self.thalia_install_bundles
            .iter()
            .find(|bundle| bundle.waiting_for_game && bundle.members.contains(&task_id))
            .map(|bundle| bundle.key)
    }

    fn task_waits_for_game(&self, task_id: u64) -> bool {
        self.installs_waiting_for_game.contains_key(&task_id)
            || self.waiting_thalia_bundle_of_task(task_id).is_some()
    }

    fn waiting_task_can_install_now(&self, task: &TaskEntry) -> bool {
        task.game_id.as_deref().is_some_and(|game_id| {
            !self.folder_batch_game_busy(game_id)
                && self
                    .state
                    .games
                    .iter()
                    .any(|game| game.definition.id == game_id && !game.is_unreal_engine())
        })
    }

    fn install_waiting_task_now(&mut self, task_id: u64) {
        if let Some(key) = self.waiting_thalia_bundle_of_task(task_id) {
            self.install_waiting_thalia_bundle(key);
            return;
        }
        let target_mod_id = self.install_target_mod_id(task_id).map(str::to_string);
        let same_mod: Vec<u64> = self
            .installs_waiting_for_game
            .keys()
            .copied()
            .filter(|other| {
                *other == task_id
                    || (target_mod_id.is_some()
                        && self.install_target_mod_id(*other) == target_mod_id.as_deref())
            })
            .collect();
        for waiting_task_id in same_mod {
            self.install_waiting_download(waiting_task_id);
        }
    }

    fn cancel_install_waiting_for_game(&mut self, task_id: u64) -> bool {
        let Some(waiting) = self.installs_waiting_for_game.remove(&task_id) else {
            return false;
        };
        Self::cleanup_runtime_temp_for_source(&ImportSource::Archive(waiting.archive));
        self.pending_browse_install_meta.remove(&task_id);
        self.pending_browse_install_safety.remove(&task_id);
        self.update_task_status(task_id, TaskStatus::Canceled);
        self.set_message_ok(self.text().install_canceled_label());
        true
    }
}

#[cfg(test)]
mod waiting_installs_tests {
    use super::*;

    #[test]
    fn first_look_at_a_game_starts_a_full_hour() {
        let mut hourly = HourlyUpdateCheck::default();
        assert_eq!(hourly.seconds_until_due("game", 100.0), 3600.0);
        assert_eq!(hourly.seconds_until_due("game", 700.0), 3000.0);
    }

    #[test]
    fn check_is_due_one_hour_after_the_last_full_check() {
        let mut hourly = HourlyUpdateCheck::default();
        hourly.full_check_went_online(["game".to_string()], 50.0);
        assert_eq!(hourly.seconds_until_due("game", 3649.0), 1.0);
        assert_eq!(hourly.seconds_until_due("game", 3650.0), 0.0);
        assert_eq!(hourly.seconds_until_due("game", 9000.0), 0.0);
    }

    #[test]
    fn a_full_check_restarts_the_hour_only_for_its_own_game() {
        let mut hourly = HourlyUpdateCheck::default();
        hourly.full_check_went_online(["game".to_string(), "other".to_string()], 0.0);
        hourly.full_check_went_online(["game".to_string()], 1800.0);
        assert_eq!(hourly.seconds_until_due("game", 3600.0), 1800.0);
        assert_eq!(hourly.seconds_until_due("other", 3600.0), 0.0);
    }

    #[test]
    fn only_the_hourly_and_forced_checks_ignore_the_cooldown() {
        assert!(!LinkedUpdateCheck::WithinCooldown.ignores_cooldown());
        assert!(LinkedUpdateCheck::Hourly.ignores_cooldown());
        assert!(LinkedUpdateCheck::Forced.ignores_cooldown());
    }

    #[test]
    fn update_started_by_hestia_waits_while_the_game_runs() {
        assert!(install_waits_for_game(
            true,
            Some(&ModStatus::Active),
            || true
        ));
    }

    #[test]
    fn update_installs_right_away_once_the_game_is_closed() {
        assert!(!install_waits_for_game(
            true,
            Some(&ModStatus::Active),
            || false
        ));
    }

    #[test]
    fn update_started_by_the_user_never_waits() {
        assert!(!install_waits_for_game(
            false,
            Some(&ModStatus::Active),
            || panic!("the game is not looked at for an update the user started")
        ));
    }

    #[test]
    fn update_of_a_mod_that_is_off_never_waits() {
        for status in [ModStatus::Disabled, ModStatus::Archived] {
            assert!(!install_waits_for_game(true, Some(&status), || panic!(
                "the game is not looked at for a mod that is off"
            )));
        }
        assert!(!install_waits_for_game(true, None, || true));
    }

    fn mod_with_status(id: &str, status: ModStatus) -> ModEntry {
        ModEntry {
            id: id.into(),
            game_id: "game".into(),
            folder_name: id.into(),
            root_path: PathBuf::from("root"),
            status,
            metadata: crate::model::ModMetadata::default(),
            discovered_tools: Vec::new(),
            archive_original_path: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            content_mtime: None,
            ini_hash: None,
            content_size_bytes: 0,
            unsafe_content: false,
            unsafe_content_auto: false,
            unsafe_content_preference: Default::default(),
            source: None,
            update_state: ModUpdateState::UpToDate,
        }
    }

    #[test]
    fn updating_a_mod_that_is_off_reloads_nothing() {
        let mods = vec![
            mod_with_status("on-mod", ModStatus::Active),
            mod_with_status("off-mod", ModStatus::Disabled),
            mod_with_status("archived-mod", ModStatus::Archived),
        ];

        assert!(mod_ids_live_in_game(&mods, &["off-mod".to_string()]).is_empty());
        assert!(mod_ids_live_in_game(&mods, &["archived-mod".to_string()]).is_empty());
        assert_eq!(
            mod_ids_live_in_game(
                &mods,
                &["off-mod".to_string(), "on-mod".to_string()]
            ),
            vec!["on-mod".to_string()]
        );
    }
}
