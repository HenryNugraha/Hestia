impl HestiaApp {
    fn push_log(&mut self, summary: String) {
        let entry = OperationLogEntry {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            summary,
        };
        self.state.operations.insert(0, entry.clone());
        if self.state.operations.len() > persistence::LOG_HISTORY_LIMIT {
            self.state
                .operations
                .truncate(persistence::LOG_HISTORY_LIMIT);
        }
        self.log_revision = self.log_revision.wrapping_add(1);
        if let Err(err) = persistence::append_operation_log(&self.portable, &entry) {
            self.report_error_message(
                format!("failed to persist log history: {err:#}"),
                Some(self.text().could_not_save_data()),
            );
        }
    }

    fn rebuild_log_display_cache_if_needed(&mut self, use_24h: bool) {
        let key = (self.log_revision, use_24h);
        if self.log_display_cache.key == Some(key) {
            return;
        }

        let mut rows = Vec::with_capacity(self.state.operations.len().saturating_mul(2));
        let mut last_date: Option<String> = None;
        for entry in self.state.operations.iter().rev() {
            let (date, time) = format_log_timestamp(entry.timestamp, use_24h);
            if last_date.as_deref() != Some(date.as_str()) {
                rows.push(LogDisplayRow::Date {
                    text: date.clone(),
                    gap_before: last_date.is_some(),
                });
                last_date = Some(date);
            }
            rows.push(LogDisplayRow::Entry {
                text: format!("[{}] {}", time, sanitize_log_subject(&entry.summary)),
            });
        }
        self.log_display_cache = LogDisplayCache {
            key: Some(key),
            rows,
        };
    }

    fn clear_log(&mut self) -> Result<usize> {
        let count = self.state.operations.len();
        persistence::clear_operation_logs(&self.portable)?;
        self.state.operations.clear();
        self.log_display_cache = LogDisplayCache::default();
        self.log_revision = self.log_revision.wrapping_add(1);
        Ok(count)
    }

    fn log_action(&mut self, action: &str, subject: &str) {
        let subject = sanitize_log_subject(subject);
        if subject.is_empty() {
            self.push_log(action.to_string());
        } else {
            self.push_log(format!("{action}: {subject}"));
        }
    }

    fn import_source_path(source: &ImportSource) -> &Path {
        match source {
            ImportSource::Folder(path) | ImportSource::Archive(path) => path.as_path(),
        }
    }

    fn write_cached_download_to_temp_archive(
        &self,
        task_id: u64,
        cache_key: &str,
        file_name: &str,
    ) -> Result<PathBuf> {
        let temp_dir = Self::runtime_temp_downloads_dir();
        fs::create_dir_all(&temp_dir)?;
        let path = temp_dir.join(format!("{}-{}", task_id, sanitize_folder_name(file_name)));
        persistence::cache_link_or_copy_to_file(&self.portable, cache_key, &path)?;
        Ok(path)
    }

    fn task_title_for_source(source: &ImportSource) -> String {
        match source {
            ImportSource::Archive(path) => importing::source_display_file_name(path),
            ImportSource::Folder(path) => path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("mod")
                .to_string(),
        }
    }

    fn add_task(
        &mut self,
        id: u64,
        kind: TaskKind,
        status: TaskStatus,
        title: String,
        game_id: Option<String>,
        total_size: Option<u64>,
        unsafe_content: bool,
    ) {
        let now = Utc::now();
        let task = TaskEntry {
            id,
            kind,
            status,
            title,
            game_id,
            created_at: now,
            updated_at: now,
            total_size,
            unsafe_content,
            retry_payload: None,
        };
        self.state.tasks.push(task.clone());
        if let Err(err) = persistence::replace_task(&self.portable, &task) {
            self.report_error_message(
                format!("failed to persist task history: {err:#}"),
                Some(self.text().could_not_save_data()),
            );
        }
        self.tasks_scroll_to_edge = true;
        self.state.show_tasks = true;
        self.tasks_window_nonce = self.tasks_window_nonce.wrapping_add(1);
        self.tasks_force_default_pos = true;
        if self.state.tasks_layout == TasksLayout::Tabbed {
            if kind == TaskKind::Download {
                self.tasks_tab = TasksTab::Downloads;
            } else if kind == TaskKind::Install {
                self.tasks_tab = TasksTab::Installs;
            }
        }
    }

    fn add_install_task(&mut self, job: &InstallJob) {
        let now = Utc::now();
        let game_id = Some(job.game_id.clone());
        let total_size = match &job.source {
            ImportSource::Archive(path) => importing::archive_source_total_size(path),
            _ => None,
        };
        if job.reuse_existing_task {
            if let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == job.id) {
                task.status = TaskStatus::Queued;
                task.kind = TaskKind::Install;
                task.title = job
                    .title
                    .clone()
                    .unwrap_or_else(|| Self::task_title_for_source(&job.source));
                task.game_id = game_id;
                task.updated_at = now;
                if task.total_size.is_none() {
                    task.total_size = total_size;
                }
                self.tasks_scroll_to_edge = true;
                let task_snapshot = task.clone();
                if let Err(err) = persistence::replace_task(&self.portable, &task_snapshot) {
                    self.report_error_message(
                        format!("failed to persist task history: {err:#}"),
                        Some(self.text().could_not_save_data()),
                    );
                }
            }
            return;
        }
        self.add_task(
            job.id,
            TaskKind::Install,
            TaskStatus::Queued,
            job.title
                .clone()
                .unwrap_or_else(|| Self::task_title_for_source(&job.source)),
            game_id,
            total_size,
            false,
        );
    }

    fn update_task_status(&mut self, job_id: u64, status: TaskStatus) {
        let mut snapshot = None;
        if let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == job_id) {
            task.status = status;
            task.updated_at = Utc::now();
            snapshot = Some(task.clone());
        }
        if let Some(task) = snapshot {
            if let Err(err) = persistence::replace_task(&self.portable, &task) {
                self.report_error_message(
                    format!("failed to persist task history: {err:#}"),
                    Some(self.text().could_not_save_data()),
                );
            }
        }
        if status.is_terminal() {
            self.note_thalia_bundle_task_finished(job_id, status);
        }
        self.save_state();
    }

    fn update_task_retry_payload(&mut self, job_id: u64, retry_payload: Option<TaskRetryPayload>) {
        let mut snapshot = None;
        if let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == job_id) {
            task.retry_payload = retry_payload;
            snapshot = Some(task.clone());
        }
        if let Some(task) = snapshot {
            if let Err(err) = persistence::replace_task(&self.portable, &task) {
                self.report_error_message(
                    format!("failed to persist task history: {err:#}"),
                    Some(self.text().could_not_save_data()),
                );
            }
        }
    }

    fn remove_task(&mut self, job_id: u64) {
        self.state.tasks.retain(|task| task.id != job_id);
        if let Err(err) = persistence::remove_task(&self.portable, job_id) {
            self.report_error_message(
                format!("failed to persist task history: {err:#}"),
                Some(self.text().could_not_save_data()),
            );
        }
        self.save_state();
    }

    fn clear_completed_tasks(&mut self) {
        self.state.tasks.retain(|task| !task.status.is_terminal());
        if let Err(err) = persistence::clear_finished_tasks(&self.portable) {
            self.report_error_message(
                format!("failed to persist task history: {err:#}"),
                Some(self.text().could_not_save_data()),
            );
        }
        self.save_state();
    }

    fn clear_cache(&mut self) -> Result<()> {
        persistence::clear_cache_and_vacuum(&self.portable)?;
        Self::cleanup_runtime_temp_downloads_best_effort();
        self.browse_image_textures.clear();
        self.browse_thumb_textures.clear();
        self.browse_image_queue.clear();
        self.browse_image_inflight.clear();
        self.forget_page_details_without_an_install_under_way();
        self.browse_state.detail_request_attempts.clear();
        self.browse_state.screenshot_overlay = None;
        self.clear_translation_caches();
        self.rebuild_texture_tracking();
        self.mark_usage_counters_dirty();
        Ok(())
    }

    fn game_archive_root(game: &GameInstall, use_default: bool) -> Option<PathBuf> {
        if !game.is_xxmi() {
            return None;
        }
        let live_root = game.mods_path(use_default)?;
        let parent = live_root.parent()?;
        Some(parent.join("Mods_Archived"))
    }

    fn archive_usage_bytes(&self) -> u64 {
        self.state
            .games
            .iter()
            .filter_map(|g| {
                Self::game_archive_root(g, self.state.static_prefs.use_default_mods_path)
            })
            .map(|root| Self::directory_size_bytes(&root))
            .sum()
    }

    fn cache_usage_bytes(&self) -> u64 {
        let db_bytes = fs::metadata(&self.portable.state_archive)
            .map(|m| m.len())
            .unwrap_or(0);
        let temp_bytes = Self::directory_size_bytes(&Self::runtime_temp_root());
        db_bytes.saturating_add(temp_bytes)
    }

    fn directory_size_bytes(root: &Path) -> u64 {
        use rayon::prelude::*;

        if !root.exists() {
            return 0;
        }

        let entries: Vec<_> = WalkDir::new(root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .collect();

        entries
            .par_iter()
            .filter_map(|entry| entry.metadata().ok())
            .map(|meta| meta.len())
            .sum()
    }

    fn clear_archives(&mut self) -> Result<usize> {
        let mut removed = 0_usize;
        for game in &self.state.games {
            let Some(root) =
                Self::game_archive_root(game, self.state.static_prefs.use_default_mods_path)
            else {
                continue;
            };
            if !root.exists() {
                continue;
            }
            for entry in fs::read_dir(&root)? {
                let entry = entry?;
                let path = entry.path();
                match self.state.static_prefs.delete_behavior {
                    DeleteBehavior::RecycleBin => xxmi::recycle_path(&path)?,
                    DeleteBehavior::Permanent => {
                        if path.is_dir() {
                            fs::remove_dir_all(&path)?;
                        } else if path.is_file() {
                            fs::remove_file(&path)?;
                        }
                    }
                }
                removed += 1;
            }
            let _ = fs::remove_dir(&root);
        }
        self.mark_usage_counters_dirty();
        Ok(removed)
    }

    fn mark_usage_counters_dirty(&mut self) {
        self.usage_counters_dirty = true;
    }

    fn refresh_usage_counters_if_needed(&mut self, now: f64) {
        let should_refresh = self.usage_counters_dirty
            || now - self.usage_counters_last_refresh >= SETTINGS_USAGE_REFRESH_SECS;
        if !should_refresh {
            return;
        }
        self.usage_cache_bytes = self.cache_usage_bytes();
        self.usage_archive_bytes = self.archive_usage_bytes();
        self.usage_counters_last_refresh = now;
        self.usage_counters_dirty = false;
    }

    fn sorted_tasks(&self, filter: impl Fn(&TaskEntry) -> bool) -> Vec<TaskEntry> {
        let mut items: Vec<TaskEntry> = self
            .state
            .tasks
            .iter()
            .filter(|task| {
                if self.state.static_prefs.unsafe_content_mode == UnsafeContentMode::HideNoCounter
                    && task.unsafe_content
                {
                    return false;
                }
                filter(task)
            })
            .cloned()
            .collect();
        items.sort_by_key(|task| task.created_at);
        if self.state.tasks_order == TasksOrder::NewestFirst {
            items.reverse();
        }
        items
    }

    fn task_status_color(status: TaskStatus) -> Color32 {
        match status {
            TaskStatus::Completed => Color32::from_rgb(96, 179, 123),
            TaskStatus::Failed => Color32::from_rgb(196, 86, 86),
            TaskStatus::Canceled => Color32::from_rgb(140, 140, 140),
            TaskStatus::Canceling => Color32::from_rgb(178, 122, 64),
            TaskStatus::Queued | TaskStatus::Installing => Color32::from_rgb(120, 154, 198),
            TaskStatus::Downloading => Color32::from_rgb(120, 154, 198),
        }
    }

    fn task_display_title(title: &str) -> (String, bool) {
        const TASK_TITLE_MAX_CHARS: usize = 38;
        const TASK_TITLE_PREFIX_CHARS: usize = 35;

        if title.chars().count() <= TASK_TITLE_MAX_CHARS {
            (title.to_string(), false)
        } else {
            (
                format!(
                    "{}...",
                    title
                        .chars()
                        .take(TASK_TITLE_PREFIX_CHARS)
                        .collect::<String>()
                ),
                true,
            )
        }
    }

    fn task_row_height(task: &TaskEntry) -> f32 {
        if matches!(
            task.status,
            TaskStatus::Queued | TaskStatus::Installing | TaskStatus::Downloading | TaskStatus::Canceling
        ) {
            68.0
        } else {
            50.0
        }
    }

    fn render_task_list(
        &mut self,
        ui: &mut Ui,
        tasks: &[TaskEntry],
        empty_text: RichText,
        scroll_to_top: bool,
    ) {
        if tasks.is_empty() {
            static_label(ui, empty_text);
            return;
        }

        let width = ui.available_width();
        if (self.task_row_advance_cache_width - width).abs() > 0.5 {
            self.task_row_advance_cache_width = width;
            self.task_row_advance_cache.clear();
        }

        let viewport = ui.clip_rect().expand(180.0);
        for task in tasks {
            let row_advance = self
                .task_row_advance_cache
                .get(&task.id)
                .filter(|(status, _)| *status == task.status)
                .map(|(_, advance)| *advance)
                .unwrap_or_else(|| Self::task_row_height(task));
            let row_top = ui.cursor().top();
            let row_bottom = row_top + row_advance;
            if row_bottom < viewport.top() || row_top > viewport.bottom() {
                ui.add_space(row_advance);
                continue;
            }

            ui.push_id(task.id, |ui| {
                self.render_task_row(ui, task);
            });
            ui.add_space(8.0);
            let measured = ui.cursor().top() - row_top;
            self.task_row_advance_cache
                .insert(task.id, (task.status, measured));
        }

        if scroll_to_top {
            ui.scroll_to_cursor(Some(egui::Align::Min));
        }
    }

    fn render_task_row(&mut self, ui: &mut Ui, task: &TaskEntry) {
        const TASK_BADGE_ACTION_GAP: f32 = -9.0;
        let text = self.text();
        let status_label = text.task_status_label(task.status);
        let status_color = Self::task_status_color(task.status);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let icon_size = 40.0;
                if self.is_app_update_task(task) {
                    if let Some(texture) = self.app_icon_texture.as_ref() {
                        ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::splat(icon_size)));
                    } else {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(icon_size), Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            6.0,
                            Color32::from_rgba_premultiplied(40, 42, 46, 200),
                        );
                    }
                } else if let Some(game_id) = task.game_id.as_deref() {
                    if !self.game_icon_textures.contains_key(game_id) {
                        self.request_icon_texture(game_id);
                    }
                    if let Some(texture) = self.game_icon_textures.get(game_id) {
                        ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::splat(icon_size)));
                    } else {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(icon_size), Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            6.0,
                            Color32::from_rgba_premultiplied(40, 42, 46, 200),
                        );
                    }
                } else {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(icon_size), Sense::hover());
                    ui.painter().rect_filled(
                        rect,
                        6.0,
                        Color32::from_rgba_premultiplied(40, 42, 46, 200),
                    );
                }
                ui.add_space(-2.0);
                ui.vertical(|ui| {
                    let (display_title, title_clamped) = Self::task_display_title(&task.title);
                    let title_response = ui.label(bold(display_title, None));
                    if title_clamped {
                        title_response.on_hover_text(&task.title);
                    }
                    ui.add_space(-6.0);
                    let time_str = format_exact_local_timestamp(task.created_at.timestamp());
                    if matches!(task.status, TaskStatus::Completed) && task.total_size.is_some() {
                        let size = format_file_size(task.total_size.unwrap());
                        ui.label(
                            RichText::new(format!("{size} • {time_str}"))
                                .small()
                                .color(Color32::from_gray(150)),
                        );
                    } else {
                        ui.label(
                            RichText::new(time_str)
                                .small()
                                .color(Color32::from_gray(150)),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cancellable = matches!(
                        task.status,
                        TaskStatus::Queued
                            | TaskStatus::Installing
                            | TaskStatus::Downloading
                            | TaskStatus::Canceling
                    );
                    let retryable_browse_download = Self::task_is_retryable_browse_download(task);
                    let has_badge_action = cancellable || retryable_browse_download;
                    ui.allocate_ui_with_layout(
                        Vec2::new(92.0, 42.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            let badge = egui::Frame::new()
                                .fill(status_color)
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin {
                                    left: 8,
                                    right: 8,
                                    top: 3,
                                    bottom: 6,
                                });
                            badge.show(ui, |ui| {
                                ui.set_min_width(62.0);
                                if has_badge_action {
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            bold(status_label, Some(12.0)).color(Color32::WHITE),
                                        );
                                        ui.add_space(TASK_BADGE_ACTION_GAP);
                                        if cancellable {
                                            let (cancel_label, enabled) =
                                                if task.status == TaskStatus::Canceling {
                                                    (text.task_canceling(), false)
                                                } else {
                                                    (text.task_cancel(), true)
                                                };
                                            let label = RichText::new(cancel_label)
                                                .size(9.5)
                                                .underline()
                                                .color(if enabled {
                                                    Color32::WHITE
                                                } else {
                                                    Color32::from_gray(210)
                                                });
                                            let response = ui.add_enabled(
                                                enabled,
                                                egui::Label::new(label)
                                                    .selectable(false)
                                                    .sense(Sense::click()),
                                            );
                                            if enabled {
                                                let response = response.on_hover_cursor(
                                                    egui::CursorIcon::PointingHand,
                                                );
                                                if response.clicked() {
                                                    self.cancel_task(task.id);
                                                }
                                            }
                                        } else if retryable_browse_download {
                                            let retry_label =
                                                if self.task_has_resumable_browse_download(task) {
                                                    text.task_resume()
                                                } else {
                                                    text.task_retry()
                                                };
                                            let response = ui
                                                .add(
                                                    egui::Label::new(
                                                        RichText::new(retry_label)
                                                            .size(9.5)
                                                            .underline()
                                                            .color(Color32::WHITE),
                                                    )
                                                    .selectable(false)
                                                    .sense(Sense::click()),
                                                )
                                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                                            if response.clicked() {
                                                self.retry_task(task.id);
                                            }
                                        }
                                    });
                                } else {
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(ui.available_width(), 24.0),
                                        egui::Layout::centered_and_justified(
                                            egui::Direction::TopDown,
                                        ),
                                        |ui| {
                                            ui.label(
                                                bold(status_label, Some(12.0))
                                                    .color(Color32::WHITE),
                                            );
                                        },
                                    );
                                }
                            });
                        },
                    );
                });
            });

            if matches!(
                task.status,
                TaskStatus::Queued
                    | TaskStatus::Installing
                    | TaskStatus::Downloading
                    | TaskStatus::Canceling
            ) {
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), INDETERMINATE_BAR_HEIGHT),
                    Sense::hover(),
                );

                ui.painter().rect_filled(
                    rect,
                    egui::CornerRadius::same(INDETERMINATE_BAR_CORNER_RADIUS),
                    INDETERMINATE_BAR_TRACK,
                );

                let one_click_offer =
                    task.status == TaskStatus::Queued && self.one_click_offer_waiting(task.id);
                let waits_for_game = task.status == TaskStatus::Queued
                    && !one_click_offer
                    && self.task_waits_for_game(task.id);
                let offers_install_now = one_click_offer
                    || (waits_for_game && self.waiting_task_can_install_now(task));
                let text_left;
                let mut text_right = String::new();
                let mut ratio = 0.0;
                let mut is_indeterminate = true;

                if task.status == TaskStatus::Downloading {
                    if let Some(progress) = self
                        .browse_download_inflight
                        .get(&task.id)
                        .map(|inflight| Arc::clone(&inflight.progress))
                        .or_else(|| self.app_update_task_progress(task.id))
                    {
                        let progress = progress.read().unwrap();
                        ratio = if let Some(total) = progress.total {
                            if total > 0 {
                                progress.downloaded as f32 / total as f32
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };
                        is_indeterminate = false;
                        text_left = if let Some(total) = progress.total {
                            format!(
                                "{} / {} ({:.1}%)",
                                format_file_size(progress.downloaded),
                                format_file_size(total),
                                ratio * 100.0
                            )
                        } else {
                            format_file_size(progress.downloaded)
                        };
                        text_right = format!("↓ {}", format_speed(progress.speed));
                    } else {
                        text_left = text.task_starting_download().to_string();
                    }
                } else {
                    text_left = match task.status {
                        TaskStatus::Queued if one_click_offer => {
                            text.one_click_not_installed_yet().to_string()
                        }
                        TaskStatus::Queued if waits_for_game => {
                            text.task_waiting_for_game_to_close().to_string()
                        }
                        TaskStatus::Queued => text.task_queued_progress().to_string(),
                        TaskStatus::Installing => text.task_installing_mod_files().to_string(),
                        TaskStatus::Canceling => text.task_canceling_task().to_string(),
                        _ => "".to_string(),
                    };
                    if let Some(size) = task.total_size {
                        text_right = format_file_size(size);
                    }
                }

                if !is_indeterminate {
                    let filled_rect = egui::Rect::from_min_size(
                        rect.min,
                        Vec2::new(rect.width() * ratio.clamp(0.0, 1.0), rect.height()),
                    );
                    ui.painter().rect_filled(
                        filled_rect,
                        egui::CornerRadius::same(4),
                        Color32::from_rgb(60, 140, 200),
                    );
                    request_animation_repaint(ui.ctx());
                } else if !waits_for_game && !one_click_offer {
                    paint_indeterminate_bar(ui, rect);
                }

                let text_color = Color32::WHITE;
                ui.painter().text(
                    rect.min + Vec2::new(6.0, 9.0),
                    egui::Align2::LEFT_CENTER,
                    text_left,
                    egui::FontId::proportional(11.5),
                    text_color,
                );
                if offers_install_now {
                    let galley = ui.painter().layout_no_wrap(
                        text.task_install_now().to_string(),
                        egui::FontId::proportional(11.5),
                        text_color,
                    );
                    let link_rect = egui::Align2::RIGHT_CENTER
                        .anchor_size(rect.max + Vec2::new(-6.0, -9.0), galley.size());
                    let response = ui
                        .interact(
                            link_rect.expand(3.0),
                            ui.id().with("install_now"),
                            Sense::click(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    ui.painter().galley(link_rect.min, galley, text_color);
                    ui.painter().hline(
                        link_rect.x_range(),
                        link_rect.bottom(),
                        egui::Stroke::new(1.0, text_color),
                    );
                    if response.clicked() {
                        if one_click_offer {
                            self.install_one_click_offer_now(task.id);
                        } else {
                            self.install_waiting_task_now(task.id);
                        }
                    }
                } else {
                    ui.painter().text(
                        rect.max + Vec2::new(-6.0, -9.0),
                        egui::Align2::RIGHT_CENTER,
                        text_right,
                        egui::FontId::proportional(11.5),
                        text_color,
                    );
                }
            }
        });
    }

    fn cancel_task(&mut self, job_id: u64) {
        if self.cancel_one_click_task(job_id) {
            return;
        }
        if self.cancel_app_update_task(job_id) {
            return;
        }
        if self.cancel_waiting_thalia_bundle_member(job_id) {
            return;
        }
        if self.cancel_install_waiting_for_game(job_id) {
            return;
        }

        if let Some(index) = self
            .browse_download_queue
            .iter()
            .position(|job| job.task_id == job_id)
        {
            let title = self.browse_download_queue[index].title.clone();
            self.browse_download_queue.remove(index);
            self.update_task_status(job_id, TaskStatus::Canceled);
            self.set_message_ok(self.text().download_canceled(&title));
            return;
        }

        if let Some(inflight) = self.browse_download_inflight.get(&job_id) {
            inflight.cancel.store(true, Ordering::Relaxed);
            self.update_task_status(job_id, TaskStatus::Canceling);
            return;
        }

        if let Some(index) = self.install_queue.iter().position(|job| job.id == job_id) {
            if let Some(job) = self.install_queue.get(index).cloned() {
                Self::cleanup_runtime_temp_for_source(&job.source);
            }
            self.install_queue.remove(index);
            self.update_task_status(job_id, TaskStatus::Canceled);
            if self.install_batch_active {
                self.install_batch_stats.skipped += 1;
            }
            let _ = self
                .install_request_tx
                .send(InstallRequest::Drop { job_id });
            self.set_message_ok(self.text().install_canceled_label());
            return;
        }

        if self.install_inflight.contains_key(&job_id) {
            let pending_import = self
                .pending_imports
                .iter()
                .any(|pending| pending.job_id == job_id);
            let pending_conflict = self
                .pending_conflicts
                .iter()
                .any(|conflict| conflict.job_id == job_id);
            let pending_framework = self.cancel_parked_framework_job(job_id);

            if pending_import || pending_conflict || pending_framework {
                self.pending_imports
                    .retain(|pending| pending.job_id != job_id);
                self.pending_conflicts
                    .retain(|conflict| conflict.job_id != job_id);
                if let Some(current) = self.install_inflight.remove(&job_id) {
                    Self::cleanup_runtime_temp_for_source(&current.source);
                }
                self.update_task_status(job_id, TaskStatus::Canceled);
                let _ = self
                    .install_request_tx
                    .send(InstallRequest::Drop { job_id });
                self.set_message_ok(self.text().install_canceled_label());
            } else {
                self.update_task_status(job_id, TaskStatus::Canceling);
                let _ = self
                    .install_request_tx
                    .send(InstallRequest::Cancel { job_id });
            }
        }
    }

    fn retry_task(&mut self, job_id: u64) {
        self.installs_started_by_hestia.remove(&job_id);
        if self.retry_browse_download_task(job_id) {
            return;
        }
    }
}
