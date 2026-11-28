#[derive(Default)]
pub(crate) struct OneClickStartup {
    pub(crate) inbox: Arc<OneClickInbox>,
    pub(crate) listener: Option<OneClickListener>,
}

enum OneClickWaitingFor {
    Library,
    Page {
        tries: u8,
    },
    Thalia {
        detail: Arc<BrowseDetailCache>,
        game_id: String,
    },
}

struct OneClickJob {
    link: OneClickLink,
    task_id: u64,
    waiting_for: OneClickWaitingFor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OfferCheck {
    NotAsked,
    Asked,
    Done,
}

struct OneClickOffer {
    link: OneClickLink,
    task_id: u64,
    check: OfferCheck,
}

struct OneClickState {
    inbox: Arc<OneClickInbox>,
    listener: Option<OneClickListener>,
    jobs: Vec<OneClickJob>,
    offers: Vec<OneClickOffer>,
    offers_loaded: bool,
    took_startup_links: bool,
    session_started_at: DateTime<Utc>,
}

const ONE_CLICK_PAGE_TRIES: u8 = 2;

impl OneClickState {
    fn new(startup: OneClickStartup) -> Self {
        Self {
            inbox: startup.inbox,
            listener: startup.listener,
            jobs: Vec::new(),
            offers: Vec::new(),
            offers_loaded: false,
            took_startup_links: false,
            session_started_at: Utc::now(),
        }
    }

    fn shut_down(&mut self) {
        self.inbox.close();
        if let Some(listener) = self.listener.as_mut() {
            listener.stop();
        }
    }

    fn owns_task(&self, task_id: u64) -> bool {
        self.jobs.iter().any(|job| job.task_id == task_id) || self.is_offer(task_id)
    }

    fn is_offer(&self, task_id: u64) -> bool {
        self.offers.iter().any(|offer| offer.task_id == task_id)
    }

    fn page_kind(&self, page_id: u64) -> Option<bool> {
        self.jobs
            .iter()
            .filter(|job| matches!(job.waiting_for, OneClickWaitingFor::Page { .. }))
            .map(|job| job.link)
            .chain(
                self.offers
                    .iter()
                    .filter(|offer| offer.check == OfferCheck::Asked)
                    .map(|offer| offer.link),
            )
            .find(|link| link.page_id == page_id)
            .map(|link| link.is_tool)
    }

    fn pages_in_use(&self) -> impl Iterator<Item = u64> + '_ {
        self.jobs
            .iter()
            .filter(|job| !matches!(job.waiting_for, OneClickWaitingFor::Library))
            .map(|job| job.link.page_id)
    }

    fn set_offer_check(&mut self, link: OneClickLink, check: OfferCheck) {
        if let Some(offer) = self.offers.iter_mut().find(|offer| offer.link == link) {
            offer.check = check;
        }
    }

    fn take_jobs_waiting_for_page(&mut self, page_id: u64) -> Vec<OneClickJob> {
        let (waiting, others) = std::mem::take(&mut self.jobs).into_iter().partition(|job| {
            job.link.page_id == page_id && matches!(job.waiting_for, OneClickWaitingFor::Page { .. })
        });
        self.jobs = others;
        waiting
    }

    fn asked_offers_for_page(&self, page_id: u64) -> Vec<OneClickLink> {
        self.offers
            .iter()
            .filter(|offer| offer.link.page_id == page_id && offer.check == OfferCheck::Asked)
            .map(|offer| offer.link)
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum OneClickPageGame {
    Known(String),
    Unsupported,
    Unknown,
}

fn one_click_mod_links_page(mod_entry: &ModEntry, link: OneClickLink) -> bool {
    mod_entry
        .source
        .as_ref()
        .and_then(|source| source.gamebanana.as_ref())
        .is_some_and(|gamebanana_link| {
            gamebanana_link.mod_id == link.page_id
                && gamebanana::is_tool_url(&gamebanana_link.url) == link.is_tool
        })
}

fn one_click_framework_copy_installed(mod_entry: &ModEntry, link: OneClickLink, file_id: u64) -> bool {
    mod_framework_record(mod_entry)
        .and_then(|record| record.page(link.page_id, link.is_tool))
        .and_then(|page| page.copy(file_id))
        .is_some_and(|copy| {
            matches!(
                copy.state,
                FrameworkCopyState::Installed | FrameworkCopyState::NotNewer
            )
        })
}

fn one_click_file_id_installed(mods: &[ModEntry], link: OneClickLink) -> bool {
    mods.iter().any(|mod_entry| {
        (one_click_mod_links_page(mod_entry, link)
            && mod_entry.source.as_ref().is_some_and(|source| {
                installed_file_ids(&source.file_set).any(|id| id == link.file_id)
            }))
            || one_click_framework_copy_installed(mod_entry, link, link.file_id)
    })
}

fn one_click_file_installed(
    mods: &[ModEntry],
    link: OneClickLink,
    file: &gamebanana::ModFile,
) -> bool {
    mods.iter().any(|mod_entry| {
        (one_click_mod_links_page(mod_entry, link)
            && mod_entry
                .source
                .as_ref()
                .is_some_and(|source| browse_review_file_is_installed(file, &source.file_set)))
            || one_click_framework_copy_installed(mod_entry, link, file.id)
    })
}

fn one_click_page_game(
    profile: &gamebanana::ProfileResponse,
    mods: &[ModEntry],
    link: OneClickLink,
) -> OneClickPageGame {
    match profile.game.as_ref().map(|game| game.id).filter(|id| *id != 0) {
        Some(gamebanana_game) => gamebanana::hestia_game_for_gamebanana(gamebanana_game)
            .map_or(OneClickPageGame::Unsupported, |game_id| {
                OneClickPageGame::Known(game_id.to_string())
            }),
        None => mods
            .iter()
            .find(|mod_entry| one_click_mod_links_page(mod_entry, link))
            .map_or(OneClickPageGame::Unknown, |mod_entry| {
                OneClickPageGame::Known(mod_entry.game_id.clone())
            }),
    }
}

fn one_click_selectable_files(profile: &gamebanana::ProfileResponse) -> Vec<gamebanana::ModFile> {
    profile
        .files
        .iter()
        .filter(|file| file.download_url.is_some())
        .cloned()
        .collect()
}

fn one_click_clicked_file(
    profile: &gamebanana::ProfileResponse,
    link: OneClickLink,
) -> Option<gamebanana::ModFile> {
    profile
        .files
        .iter()
        .chain(&profile.archived_files)
        .find(|file| file.id == link.file_id)
        .cloned()
}

fn one_click_download_task_matches(task: &TaskEntry, link: OneClickLink) -> bool {
    !task.status.is_terminal()
        && matches!(
            &task.retry_payload,
            Some(TaskRetryPayload::BrowseDownload(payload))
                if payload.mod_id == link.page_id
                    && payload.is_tool == link.is_tool
                    && (payload.file.id == link.file_id
                        || payload.selected_files.iter().any(|file| file.id == link.file_id))
        )
}

impl HestiaApp {
    pub(crate) fn with_one_click(mut self, startup: OneClickStartup) -> Self {
        self.one_click = OneClickState::new(startup);
        self
    }

    fn one_click_owns_task(&self, task_id: u64) -> bool {
        self.one_click.owns_task(task_id)
    }

    fn one_click_offer_waiting(&self, task_id: u64) -> bool {
        self.one_click.is_offer(task_id)
    }

    fn one_click_page_name(&self, profile: &gamebanana::ProfileResponse) -> String {
        let name = profile.name.trim();
        if name.is_empty() {
            self.text().one_click_task_title().to_string()
        } else {
            name.to_string()
        }
    }

    fn poll_one_click(&mut self, frame: &eframe::Frame) {
        let arrived = self.one_click.inbox.take();
        let arrived_any = !arrived.is_empty();
        for link in arrived {
            self.accept_one_click_link(link);
        }
        if arrived_any
            && self.one_click.took_startup_links
            && self.state.static_prefs.one_click_arrival == OneClickArrival::BringToFront
            && let Some(window) = game_overlay_host_window(frame)
        {
            crate::protocol::bring_window_forward(window);
        }
        self.one_click.took_startup_links = true;
        if self.startup_launch_pending
            || self.startup_scan_loading
            || self.startup_path_scan.is_some()
            || self.profile_operation_locks_app()
        {
            return;
        }
        if !self.one_click.offers_loaded {
            self.one_click.offers_loaded = true;
            self.load_one_click_offers();
        }
        self.start_one_click_jobs();
        self.check_one_click_offers();
    }

    fn accept_one_click_link(&mut self, link: OneClickLink) {
        if self.one_click.jobs.iter().any(|job| job.link == link) {
            return;
        }
        if let Some(index) = self.one_click.offers.iter().position(|offer| offer.link == link) {
            let offer = self.one_click.offers.remove(index);
            self.one_click.jobs.push(OneClickJob {
                link,
                task_id: offer.task_id,
                waiting_for: OneClickWaitingFor::Library,
            });
            self.show_one_click_tasks();
            return;
        }
        if self
            .state
            .tasks
            .iter()
            .any(|task| one_click_download_task_matches(task, link))
        {
            self.forget_one_click(link);
            self.show_one_click_tasks();
            return;
        }
        let task_id = self.next_background_job_id();
        self.add_task(
            task_id,
            TaskKind::Download,
            TaskStatus::Queued,
            self.text().one_click_task_title().to_string(),
            None,
            None,
            false,
        );
        self.remember_one_click_task(link, task_id);
        self.one_click.jobs.push(OneClickJob {
            link,
            task_id,
            waiting_for: OneClickWaitingFor::Library,
        });
    }

    fn show_one_click_tasks(&mut self) {
        self.state.show_tasks = true;
        self.tasks_window_nonce = self.tasks_window_nonce.wrapping_add(1);
        self.tasks_force_default_pos = true;
        if self.state.tasks_layout == TasksLayout::Tabbed {
            self.tasks_tab = TasksTab::Downloads;
        }
    }

    fn remember_one_click_task(&mut self, link: OneClickLink, task_id: u64) {
        let canonical = link.canonical();
        let saved = persistence::remember_one_click_link(&self.portable, &canonical).and_then(|()| {
            persistence::set_one_click_link_task(&self.portable, &canonical, Some(task_id))
        });
        if let Err(err) = saved {
            self.log_warn(format!("1-click: could not remember {canonical}: {err:#}"));
        }
    }

    fn forget_one_click(&mut self, link: OneClickLink) {
        let canonical = link.canonical();
        if let Err(err) = persistence::forget_one_click_link(&self.portable, &canonical) {
            self.log_warn(format!("1-click: could not forget {canonical}: {err:#}"));
        }
    }

    fn fail_one_click(&mut self, link: OneClickLink, task_id: u64) {
        self.update_task_status(task_id, TaskStatus::Failed);
        self.forget_one_click(link);
    }

    fn park_one_click(&mut self, link: OneClickLink, task_id: u64) {
        self.one_click.offers.push(OneClickOffer {
            link,
            task_id,
            check: OfferCheck::Done,
        });
    }

    fn finish_one_click_already_installed(&mut self, link: OneClickLink, task_id: u64, name: &str) {
        self.remove_task(task_id);
        self.forget_one_click(link);
        self.set_message_ok(self.text().one_click_already_installed(name));
    }

    fn rename_one_click_task(&mut self, task_id: u64, title: &str, game_id: Option<&str>) {
        let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == task_id) else {
            return;
        };
        task.title = title.to_string();
        if let Some(game_id) = game_id {
            task.game_id = Some(game_id.to_string());
        }
        task.updated_at = Utc::now();
        let snapshot = task.clone();
        if let Err(err) = persistence::replace_task(&self.portable, &snapshot) {
            self.report_error_message(
                format!("failed to persist task history: {err:#}"),
                Some(self.text().could_not_save_data()),
            );
        }
    }

    fn restore_one_click_page(&mut self, link: OneClickLink, detail: &Arc<BrowseDetailCache>) {
        if self
            .browse_state
            .details
            .get(&link.page_id)
            .is_none_or(|current| current.is_tool != link.is_tool)
        {
            self.browse_state
                .details
                .insert(link.page_id, Arc::clone(detail));
        }
    }

    fn start_one_click_jobs(&mut self) {
        let mut requested: HashSet<u64> = self
            .one_click
            .jobs
            .iter()
            .filter(|job| matches!(job.waiting_for, OneClickWaitingFor::Page { .. }))
            .map(|job| job.link.page_id)
            .collect();
        let mut pages = Vec::new();
        for job in &mut self.one_click.jobs {
            if matches!(job.waiting_for, OneClickWaitingFor::Library) {
                job.waiting_for = OneClickWaitingFor::Page { tries: 1 };
                if requested.insert(job.link.page_id) {
                    pages.push(job.link.page_id);
                }
            }
        }
        for page_id in pages {
            self.request_browse_detail_refresh(page_id);
        }
    }

    fn check_one_click_offers(&mut self) {
        let not_asked: Vec<OneClickLink> = self
            .one_click
            .offers
            .iter()
            .filter(|offer| offer.check == OfferCheck::NotAsked)
            .map(|offer| offer.link)
            .collect();
        for link in not_asked {
            if let Some(detail) = self
                .browse_state
                .details
                .get(&link.page_id)
                .filter(|detail| detail.is_tool == link.is_tool)
                .cloned()
            {
                self.check_one_click_offer(link, &detail);
                continue;
            }
            self.one_click.set_offer_check(link, OfferCheck::Asked);
            self.request_browse_detail(link.page_id);
            let loading = self.browse_state.loading_details.contains_key(&link.page_id);
            let present = self
                .browse_state
                .details
                .get(&link.page_id)
                .is_some_and(|detail| detail.is_tool == link.is_tool);
            if !loading && !present {
                self.one_click.set_offer_check(link, OfferCheck::Done);
            }
        }
    }

    fn load_one_click_offers(&mut self) {
        let remembered = match persistence::load_one_click_links(&self.portable) {
            Ok(remembered) => remembered,
            Err(err) => {
                self.log_warn(format!("1-click: could not read remembered links: {err:#}"));
                return;
            }
        };
        for row in remembered {
            let Some(link) = OneClickLink::parse(&row.link) else {
                if let Err(err) = persistence::forget_one_click_link(&self.portable, &row.link) {
                    self.log_warn(format!("1-click: could not forget {}: {err:#}", row.link));
                }
                continue;
            };
            if self.one_click.jobs.iter().any(|job| job.link == link)
                || self.one_click.offers.iter().any(|offer| offer.link == link)
            {
                continue;
            }
            if one_click_file_id_installed(&self.state.mods, link) {
                self.forget_one_click(link);
                self.log_warn(format!(
                    "1-click: {} was installed since it was clicked",
                    link.canonical()
                ));
                continue;
            }
            let session_started_at = self.one_click.session_started_at;
            if let Some(old_task) = row.task_id
                && self.state.tasks.iter().any(|task| {
                    task.id == old_task
                        && task.kind == TaskKind::Download
                        && task.status.is_terminal()
                        && task.created_at < session_started_at
                })
            {
                self.remove_task(old_task);
            }
            let task_id = self.next_background_job_id();
            self.add_task(
                task_id,
                TaskKind::Download,
                TaskStatus::Queued,
                self.text().one_click_task_title().to_string(),
                None,
                None,
                false,
            );
            if let Err(err) =
                persistence::set_one_click_link_task(&self.portable, &link.canonical(), Some(task_id))
            {
                self.log_warn(format!("1-click: could not remember {}: {err:#}", link.canonical()));
            }
            self.one_click.offers.push(OneClickOffer {
                link,
                task_id,
                check: OfferCheck::NotAsked,
            });
        }
    }

    fn one_click_replacements(
        &self,
        link: OneClickLink,
        game_id: Option<&str>,
        profile: &gamebanana::ProfileResponse,
        clicked: &gamebanana::ModFile,
        selectable: &[gamebanana::ModFile],
    ) -> Vec<gamebanana::ModFile> {
        let tracked = file_set_tracking_identified_file(clicked);
        let items = vec![(selected_file_baseline_ts(&tracked), tracked)];
        let outfit_profile = game_id.and_then(|game_id| {
            let copies =
                framework_covered_file_ids(&self.state.mods, game_id, link.page_id, link.is_tool);
            profile_without_framework_copies(profile, &copies, items.iter().map(|(_, file_set)| file_set))
        });
        evaluate_file_set_update_group(&items, outfit_profile.as_ref().unwrap_or(profile))
            .first()
            .map(|evaluation| {
                update_candidate_files_from_signature(evaluation.signature.as_ref(), selectable)
            })
            .unwrap_or_default()
    }

    fn one_click_offer_file_installed(
        &self,
        link: OneClickLink,
        game_id: Option<&str>,
        profile: &gamebanana::ProfileResponse,
    ) -> bool {
        if one_click_file_id_installed(&self.state.mods, link) {
            return true;
        }
        let Some(clicked) = one_click_clicked_file(profile, link) else {
            return false;
        };
        if one_click_file_installed(&self.state.mods, link, &clicked) {
            return true;
        }
        let selectable = one_click_selectable_files(profile);
        self.one_click_replacements(link, game_id, profile, &clicked, &selectable)
            .iter()
            .any(|replacement| one_click_file_installed(&self.state.mods, link, replacement))
    }

    fn check_one_click_offer(&mut self, link: OneClickLink, detail: &Arc<BrowseDetailCache>) {
        let Some(task_id) = self
            .one_click
            .offers
            .iter()
            .find(|offer| offer.link == link)
            .map(|offer| offer.task_id)
        else {
            return;
        };
        let profile = &detail.profile;
        let name = self.one_click_page_name(profile);
        let game = one_click_page_game(profile, &self.state.mods, link);
        let known_game = match &game {
            OneClickPageGame::Known(game_id) => Some(game_id.clone()),
            OneClickPageGame::Unsupported | OneClickPageGame::Unknown => None,
        };
        let message = if gamebanana::is_unavailable(profile) {
            Some((self.text().one_click_page_gone().to_string(), true))
        } else if game == OneClickPageGame::Unsupported {
            Some((self.text().one_click_unsupported_game(&name), true))
        } else if self.one_click_offer_file_installed(link, known_game.as_deref(), profile) {
            Some((self.text().one_click_already_installed(&name), false))
        } else {
            None
        };
        if let Some((message, is_warning)) = message {
            self.one_click.offers.retain(|offer| offer.link != link);
            self.remove_task(task_id);
            self.forget_one_click(link);
            if is_warning {
                self.report_warn(message.clone(), Some(&message));
            } else {
                self.set_message_ok(message);
            }
            return;
        }
        self.rename_one_click_task(task_id, &name, known_game.as_deref());
        self.one_click.set_offer_check(link, OfferCheck::Done);
    }

    fn resolve_one_click(&mut self, job: OneClickJob, detail: Arc<BrowseDetailCache>) {
        let link = job.link;
        let task_id = job.task_id;
        let profile = &detail.profile;
        if gamebanana::is_unavailable(profile) {
            self.fail_one_click(link, task_id);
            let message = self.text().one_click_page_gone();
            self.report_warn(message, Some(message));
            return;
        }
        let name = self.one_click_page_name(profile);
        let game_id = match one_click_page_game(profile, &self.state.mods, link) {
            OneClickPageGame::Known(game_id) => game_id,
            OneClickPageGame::Unsupported | OneClickPageGame::Unknown => {
                self.fail_one_click(link, task_id);
                let message = self.text().one_click_unsupported_game(&name);
                self.report_warn(message.clone(), Some(&message));
                return;
            }
        };
        self.rename_one_click_task(task_id, &name, Some(&game_id));
        if !self.game_can_download_mods(&game_id) {
            self.fail_one_click(link, task_id);
            self.report_warn(
                self.game_mod_setup_message(&game_id),
                Some(self.text().install_unavailable()),
            );
            return;
        }
        self.restore_one_click_page(link, &detail);
        let selectable = one_click_selectable_files(profile);
        let Some(clicked) = one_click_clicked_file(profile, link) else {
            self.open_one_click_picker(link, task_id, &game_id, &detail, selectable, &[]);
            return;
        };
        if one_click_file_installed(&self.state.mods, link, &clicked) {
            self.finish_one_click_already_installed(link, task_id, &name);
            return;
        }
        let replacements =
            self.one_click_replacements(link, Some(&game_id), profile, &clicked, &selectable);
        if replacements
            .iter()
            .any(|replacement| one_click_file_installed(&self.state.mods, link, replacement))
        {
            self.finish_one_click_already_installed(link, task_id, &name);
            return;
        }
        if selectable.iter().any(|file| file.id == clicked.id) {
            self.install_one_click_file(link, task_id, &game_id, &detail, clicked);
            return;
        }
        match replacements.as_slice() {
            [replacement] => {
                let replacement = replacement.clone();
                self.install_one_click_file(link, task_id, &game_id, &detail, replacement);
            }
            [] if !link.is_tool => {
                let asked = self
                    .frameworks
                    .request_tx
                    .send(FrameworkRequest::AskReplacement {
                        page_id: link.page_id,
                        file_id: link.file_id,
                    })
                    .is_ok();
                if asked {
                    self.one_click.jobs.push(OneClickJob {
                        link,
                        task_id,
                        waiting_for: OneClickWaitingFor::Thalia { detail, game_id },
                    });
                } else {
                    self.open_one_click_picker(link, task_id, &game_id, &detail, selectable, &[]);
                }
            }
            _ => {
                let preselected: Vec<u64> = replacements.iter().map(|file| file.id).collect();
                self.open_one_click_picker(
                    link,
                    task_id,
                    &game_id,
                    &detail,
                    selectable,
                    &preselected,
                );
            }
        }
    }

    fn install_one_click_file(
        &mut self,
        link: OneClickLink,
        task_id: u64,
        game_id: &str,
        detail: &Arc<BrowseDetailCache>,
        file: gamebanana::ModFile,
    ) {
        if one_click_file_installed(&self.state.mods, link, &file) {
            let name = self.one_click_page_name(&detail.profile);
            self.finish_one_click_already_installed(link, task_id, &name);
            return;
        }
        let selectable = one_click_selectable_files(&detail.profile);
        let mut group_items = Vec::new();
        let mut group_mod_ids = Vec::new();
        for mod_entry in self
            .state
            .mods
            .iter()
            .filter(|mod_entry| mod_entry.game_id == game_id && one_click_mod_links_page(mod_entry, link))
        {
            let Some(source) = mod_entry.source.as_ref() else {
                continue;
            };
            group_mod_ids.push(mod_entry.id.clone());
            group_items.push((
                selected_file_baseline_ts(&source.file_set),
                source.file_set.clone(),
            ));
        }
        if !group_items.is_empty() {
            let full_profile: &gamebanana::ProfileResponse = &detail.profile;
            let copies =
                framework_covered_file_ids(&self.state.mods, game_id, link.page_id, link.is_tool);
            let outfit_profile = profile_without_framework_copies(
                full_profile,
                &copies,
                group_items.iter().map(|(_, file_set)| file_set),
            );
            let evaluations = evaluate_file_set_update_group(
                &group_items,
                outfit_profile.as_ref().unwrap_or(full_profile),
            );
            let update_target = evaluations
                .iter()
                .zip(&group_mod_ids)
                .find(|(evaluation, _)| {
                    update_candidate_files_from_signature(evaluation.signature.as_ref(), &selectable)
                        .iter()
                        .any(|candidate| candidate.id == file.id)
                })
                .map(|(_, mod_entry_id)| mod_entry_id.clone());
            if let Some(mod_entry_id) = update_target {
                self.start_one_click_update(link, task_id, &mod_entry_id);
                return;
            }
        }
        self.forget_one_click(link);
        self.restore_one_click_page(link, detail);
        let install_state = self.state.static_prefs.mod_install_state;
        self.queue_browse_download(
            game_id.to_string(),
            link.page_id,
            file.clone(),
            vec![file],
            Some(task_id),
            detail.unsafe_content,
            None,
            None,
            install_state,
            true,
            None,
        );
    }

    fn start_one_click_update(&mut self, link: OneClickLink, task_id: u64, mod_entry_id: &str) {
        let already_updating = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_entry_id)
            .is_some_and(|mod_entry| self.has_active_update_for_mod(mod_entry));
        if already_updating {
            self.remove_task(task_id);
            self.forget_one_click(link);
            self.show_one_click_tasks();
            return;
        }
        if self.queue_update_apply(mod_entry_id) {
            self.remove_task(task_id);
            self.forget_one_click(link);
        } else {
            self.park_one_click(link, task_id);
        }
    }

    fn open_one_click_picker(
        &mut self,
        link: OneClickLink,
        task_id: u64,
        game_id: &str,
        detail: &Arc<BrowseDetailCache>,
        selectable: Vec<gamebanana::ModFile>,
        preselected: &[u64],
    ) {
        if selectable.is_empty() {
            self.fail_one_click(link, task_id);
            self.report_warn(
                self.text().no_downloadable_files_found(),
                Some(self.text().no_downloadable_files_found()),
            );
            return;
        }
        self.remove_task(task_id);
        self.forget_one_click(link);
        self.restore_one_click_page(link, detail);
        open_file_prompt_window(
            &mut self.browse_state.file_prompts,
            BrowseFilePrompt {
                mod_id: link.page_id,
                game_id: game_id.to_string(),
                page_details: Arc::clone(detail),
                window_cascade_step: 0,
                files: selectable
                    .into_iter()
                    .map(|file| BrowseSelectableFile {
                        selected: preselected.contains(&file.id),
                        file,
                    })
                    .collect(),
                update_folder_name: None,
                update_target_mod_id: None,
                folder_name_after_update: None,
                install_state: self.state.static_prefs.mod_install_state,
                preserve_existing_state: true,
                file_review: None,
            },
        );
        self.set_message_ok(self.text().one_click_file_unavailable());
        self.log_warn(format!(
            "1-click: file {} isn't downloadable from page {}, asked which file to install",
            link.file_id, link.page_id
        ));
    }

    fn one_click_page_loaded(&mut self, page_id: u64, detail: &Arc<BrowseDetailCache>) {
        let mut retry_page = false;
        for job in self.one_click.take_jobs_waiting_for_page(page_id) {
            if job.link.is_tool == detail.is_tool {
                self.resolve_one_click(job, Arc::clone(detail));
                continue;
            }
            let OneClickWaitingFor::Page { tries } = job.waiting_for else {
                continue;
            };
            if tries < ONE_CLICK_PAGE_TRIES {
                self.one_click.jobs.push(OneClickJob {
                    waiting_for: OneClickWaitingFor::Page { tries: tries + 1 },
                    ..job
                });
                retry_page = true;
            } else {
                self.log_warn(format!(
                    "1-click: page {page_id} didn't load as the kind the link names"
                ));
                self.park_one_click(job.link, job.task_id);
            }
        }
        if retry_page {
            self.request_browse_detail_refresh(page_id);
        }
        for link in self.one_click.asked_offers_for_page(page_id) {
            if link.is_tool == detail.is_tool {
                self.check_one_click_offer(link, detail);
            } else {
                self.one_click.set_offer_check(link, OfferCheck::Done);
            }
        }
    }

    fn one_click_page_warned(&mut self, page_id: u64, page_gone: bool) {
        self.one_click_jobs_lost_page(page_id, page_gone);
        if page_gone {
            self.one_click_offers_lost_page(page_id);
        }
    }

    fn one_click_page_failed(&mut self, page_id: u64, page_gone: bool) -> bool {
        let handled_jobs = self.one_click_jobs_lost_page(page_id, page_gone);
        let handled_offers = if page_gone {
            self.one_click_offers_lost_page(page_id)
        } else {
            let asked = self.one_click.asked_offers_for_page(page_id);
            for link in &asked {
                self.one_click.set_offer_check(*link, OfferCheck::Done);
            }
            !asked.is_empty()
        };
        handled_jobs || handled_offers
    }

    fn one_click_jobs_lost_page(&mut self, page_id: u64, page_gone: bool) -> bool {
        let waiting = self.one_click.take_jobs_waiting_for_page(page_id);
        let handled = !waiting.is_empty();
        for job in waiting {
            if page_gone {
                self.fail_one_click(job.link, job.task_id);
                let message = self.text().one_click_page_gone();
                self.report_warn(message, Some(message));
            } else {
                self.park_one_click(job.link, job.task_id);
                let message = self.text().one_click_unreachable();
                self.report_warn(message, Some(message));
            }
        }
        handled
    }

    fn one_click_offers_lost_page(&mut self, page_id: u64) -> bool {
        let asked = self.one_click.asked_offers_for_page(page_id);
        for link in &asked {
            let Some(index) = self.one_click.offers.iter().position(|offer| offer.link == *link)
            else {
                continue;
            };
            let offer = self.one_click.offers.remove(index);
            self.remove_task(offer.task_id);
            self.forget_one_click(offer.link);
            let message = self.text().one_click_page_gone();
            self.report_warn(message, Some(message));
        }
        !asked.is_empty()
    }

    fn one_click_replacement_answered(
        &mut self,
        page_id: u64,
        file_id: u64,
        answer: Option<Box<thalia::UpdateMatchResponse>>,
    ) {
        let Some(index) = self.one_click.jobs.iter().position(|job| {
            job.link.page_id == page_id
                && job.link.file_id == file_id
                && !job.link.is_tool
                && matches!(job.waiting_for, OneClickWaitingFor::Thalia { .. })
        }) else {
            return;
        };
        let job = self.one_click.jobs.remove(index);
        let OneClickWaitingFor::Thalia { detail, game_id } = job.waiting_for else {
            return;
        };
        let selectable = one_click_selectable_files(&detail.profile);
        let Some(answer) = answer else {
            self.open_one_click_picker(job.link, job.task_id, &game_id, &detail, selectable, &[]);
            return;
        };
        let update_file = (answer.action == thalia::UpdateMatchAction::Update
            && answer.requires.is_empty())
        .then_some(answer.id)
        .flatten()
        .and_then(|id| selectable.iter().find(|file| file.id == id).cloned());
        if let Some(file) = update_file {
            self.install_one_click_file(job.link, job.task_id, &game_id, &detail, file);
            return;
        }
        let preselected: Vec<u64> = answer
            .id
            .into_iter()
            .chain(answer.requires.iter().map(|required| required.id))
            .collect();
        self.open_one_click_picker(
            job.link,
            job.task_id,
            &game_id,
            &detail,
            selectable,
            &preselected,
        );
    }

    fn cancel_one_click_task(&mut self, task_id: u64) -> bool {
        if let Some(index) = self.one_click.jobs.iter().position(|job| job.task_id == task_id) {
            let job = self.one_click.jobs.remove(index);
            self.forget_one_click(job.link);
            self.update_task_status(task_id, TaskStatus::Canceled);
            self.set_message_ok(self.text().install_canceled_label());
            return true;
        }
        if let Some(index) = self
            .one_click
            .offers
            .iter()
            .position(|offer| offer.task_id == task_id)
        {
            let offer = self.one_click.offers.remove(index);
            self.forget_one_click(offer.link);
            self.update_task_status(task_id, TaskStatus::Canceled);
            return true;
        }
        false
    }

    fn install_one_click_offer_now(&mut self, task_id: u64) {
        let Some(index) = self
            .one_click
            .offers
            .iter()
            .position(|offer| offer.task_id == task_id)
        else {
            return;
        };
        let offer = self.one_click.offers.remove(index);
        self.one_click.jobs.push(OneClickJob {
            link: offer.link,
            task_id: offer.task_id,
            waiting_for: OneClickWaitingFor::Library,
        });
    }
}

#[cfg(test)]
mod one_click_tests {
    use super::*;
    use crate::model::FrameworkPage;

    const MOD_LINK: OneClickLink = OneClickLink {
        page_id: 500,
        file_id: 7,
        is_tool: false,
    };

    fn file(id: u64, name: &str, date_added: i64) -> gamebanana::ModFile {
        gamebanana::ModFile {
            id,
            file_name: name.to_string(),
            file_size: 1,
            date_added,
            download_count: 0,
            description: None,
            version: None,
            download_url: Some(format!("https://gamebanana.com/dl/{id}")),
            is_archived: false,
            md5: None,
        }
    }

    fn mod_entry(id: &str, game_id: &str, source: Option<ModSourceData>) -> ModEntry {
        ModEntry {
            id: id.to_string(),
            game_id: game_id.to_string(),
            folder_name: id.to_string(),
            root_path: PathBuf::from(format!("C:/mods/{id}")),
            status: ModStatus::Active,
            metadata: Default::default(),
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
            source,
            update_state: Default::default(),
        }
    }

    fn linked_mod(id: &str, game_id: &str, url: &str, page_id: u64, files: &[&gamebanana::ModFile]) -> ModEntry {
        mod_entry(
            id,
            game_id,
            Some(ModSourceData {
                gamebanana: Some(GameBananaLink {
                    mod_id: page_id,
                    url: url.to_string(),
                }),
                file_set: FileSetRecipe {
                    selected_file_ids: files.iter().map(|file| file.id).collect(),
                    selected_file_names: files.iter().map(|file| file.file_name.clone()).collect(),
                    selected_files_meta: files
                        .iter()
                        .map(|file| tracked_file_meta_from_mod_file(file))
                        .collect(),
                    ..FileSetRecipe::default()
                },
                ..ModSourceData::default()
            }),
        )
    }

    fn framework_mod(page_id: u64, file_id: u64, state: FrameworkCopyState) -> ModEntry {
        mod_entry(
            "framework",
            "genshin",
            Some(ModSourceData {
                framework: Some(FrameworkRecord {
                    pages: vec![FrameworkPage {
                        page_id,
                        copies: vec![FrameworkCopy {
                            file_id,
                            state,
                            ..FrameworkCopy::default()
                        }],
                        ..FrameworkPage::default()
                    }],
                    ..FrameworkRecord::default()
                }),
                ..ModSourceData::default()
            }),
        )
    }

    fn profile_for_game(game_id: Option<u64>) -> gamebanana::ProfileResponse {
        gamebanana::ProfileResponse {
            id: MOD_LINK.page_id,
            name: "Outfit".to_string(),
            game: game_id.map(|id| gamebanana::SubmissionGame {
                id,
                name: "Game".to_string(),
            }),
            ..gamebanana::ProfileResponse::default()
        }
    }

    #[test]
    fn a_mod_links_the_page_only_for_the_same_kind() {
        let mod_page = linked_mod("a", "genshin", "https://gamebanana.com/mods/500", 500, &[]);
        let tool_page = linked_mod("b", "genshin", "https://gamebanana.com/tools/500", 500, &[]);
        let other_page = linked_mod("c", "genshin", "https://gamebanana.com/mods/501", 501, &[]);
        assert!(one_click_mod_links_page(&mod_page, MOD_LINK));
        assert!(!one_click_mod_links_page(&tool_page, MOD_LINK));
        assert!(!one_click_mod_links_page(&other_page, MOD_LINK));
        assert!(one_click_mod_links_page(
            &tool_page,
            OneClickLink {
                is_tool: true,
                ..MOD_LINK
            }
        ));
    }

    #[test]
    fn the_exact_file_counts_as_installed_in_any_game() {
        let clicked = file(7, "outfit.zip", 10);
        let other = file(8, "other.zip", 20);
        let mods = vec![linked_mod(
            "a",
            "zzz",
            "https://gamebanana.com/mods/500",
            500,
            &[&clicked],
        )];
        assert!(one_click_file_installed(&mods, MOD_LINK, &clicked));
        assert!(one_click_file_id_installed(&mods, MOD_LINK));
        assert!(!one_click_file_installed(&mods, MOD_LINK, &other));
        let tool_link = OneClickLink {
            is_tool: true,
            ..MOD_LINK
        };
        assert!(!one_click_file_installed(&mods, tool_link, &clicked));
        assert!(!one_click_file_id_installed(&mods, tool_link));
    }

    #[test]
    fn a_framework_copy_counts_only_when_judged_installed_or_not_newer() {
        let clicked = file(7, "framework.zip", 10);
        for (state, installed) in [
            (FrameworkCopyState::Installed, true),
            (FrameworkCopyState::NotNewer, true),
            (FrameworkCopyState::Newer, false),
            (FrameworkCopyState::Unjudged, false),
            (FrameworkCopyState::AskThalia, false),
        ] {
            let mods = vec![framework_mod(500, 7, state)];
            assert_eq!(one_click_file_installed(&mods, MOD_LINK, &clicked), installed);
            assert_eq!(one_click_file_id_installed(&mods, MOD_LINK), installed);
        }
    }

    #[test]
    fn the_page_game_comes_from_the_page_then_from_a_linked_mod() {
        let genshin = 8552;
        assert_eq!(
            one_click_page_game(&profile_for_game(Some(genshin)), &[], MOD_LINK),
            OneClickPageGame::Known("genshin".to_string())
        );
        assert_eq!(
            one_click_page_game(&profile_for_game(Some(u64::MAX)), &[], MOD_LINK),
            OneClickPageGame::Unsupported
        );
        assert_eq!(
            one_click_page_game(&profile_for_game(None), &[], MOD_LINK),
            OneClickPageGame::Unknown
        );
        let mods = vec![linked_mod("a", "zzz", "https://gamebanana.com/mods/500", 500, &[])];
        assert_eq!(
            one_click_page_game(&profile_for_game(None), &mods, MOD_LINK),
            OneClickPageGame::Known("zzz".to_string())
        );
        assert_eq!(
            one_click_page_game(&profile_for_game(Some(0)), &mods, MOD_LINK),
            OneClickPageGame::Known("zzz".to_string())
        );
    }

    #[test]
    fn the_clicked_file_is_found_among_archived_files_too() {
        let mut profile = profile_for_game(None);
        profile.files = vec![file(8, "new.zip", 20)];
        let mut archived = file(7, "old.zip", 10);
        archived.download_url = None;
        profile.archived_files = vec![archived];
        assert_eq!(one_click_clicked_file(&profile, MOD_LINK).map(|file| file.id), Some(7));
        assert_eq!(
            one_click_selectable_files(&profile)
                .iter()
                .map(|file| file.id)
                .collect::<Vec<_>>(),
            vec![8]
        );
        let missing = OneClickLink {
            file_id: 9,
            ..MOD_LINK
        };
        assert!(one_click_clicked_file(&profile, missing).is_none());
    }

    #[test]
    fn a_queued_download_of_the_same_file_catches_a_second_click() {
        let payload_file = BrowseDownloadTaskFile {
            id: 7,
            file_name: "outfit.zip".to_string(),
            file_size: 1,
            date_added: 10,
            download_count: 0,
            description: None,
            version: None,
            download_url: None,
            is_archived: false,
            md5: None,
        };
        let mut task = TaskEntry {
            id: 1,
            kind: TaskKind::Download,
            status: TaskStatus::Downloading,
            title: "outfit.zip".to_string(),
            game_id: Some("genshin".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            total_size: None,
            unsafe_content: false,
            retry_payload: Some(TaskRetryPayload::BrowseDownload(BrowseDownloadTaskPayload {
                game_id: "genshin".to_string(),
                mod_id: 500,
                file: payload_file,
                selected_files: Vec::new(),
                unsafe_content: false,
                update_folder_name: None,
                update_target_mod_id: None,
                install_state: ModInstallState::Auto,
                install_disabled: None,
                preserve_existing_state: true,
                folder_name_after_update: None,
                profile_json: None,
                profile_cached_at: None,
                is_tool: false,
                explicit_resolution: None,
                thalia_bundle: false,
            })),
        };
        assert!(one_click_download_task_matches(&task, MOD_LINK));
        assert!(!one_click_download_task_matches(
            &task,
            OneClickLink {
                is_tool: true,
                ..MOD_LINK
            }
        ));
        assert!(!one_click_download_task_matches(
            &task,
            OneClickLink {
                file_id: 8,
                ..MOD_LINK
            }
        ));
        task.status = TaskStatus::Failed;
        assert!(!one_click_download_task_matches(&task, MOD_LINK));
    }
}
