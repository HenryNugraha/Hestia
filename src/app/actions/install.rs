fn initial_candidate_install_status(
    requested: ModInstallState,
    preserved: Option<ModStatus>,
) -> ModStatus {
    match preserved {
        Some(ModStatus::Archived) => ModStatus::Active,
        Some(status) => status,
        None => requested.staged_status(),
    }
}

fn update_target_roots_for_existing_mod(
    target_root: PathBuf,
    disabled_target_root: Option<PathBuf>,
    mods: &[ModEntry],
    game_id: &str,
    target_id: Option<&str>,
    backend: GameBackend,
) -> (PathBuf, Option<PathBuf>) {
    let Some(target_id) = target_id else {
        return (target_root, disabled_target_root);
    };
    let Some(target) = mods
        .iter()
        .find(|mod_entry| mod_entry.id == target_id && mod_entry.game_id == game_id)
    else {
        return (target_root, disabled_target_root);
    };
    if backend == GameBackend::Xxmi || target.status == ModStatus::Archived {
        let target_root = target
            .root_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or(target_root);
        return (target_root, disabled_target_root);
    }
    let Some(disabled_target_root) = disabled_target_root else {
        return (target_root, None);
    };
    let source_root = if target.status == ModStatus::Disabled {
        &disabled_target_root
    } else {
        &target_root
    };
    let Ok(relative_target) = target.root_path.strip_prefix(source_root) else {
        return (target_root, Some(disabled_target_root));
    };
    if relative_target
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return (target_root, Some(disabled_target_root));
    }
    let Some(relative_parent) = relative_target.parent() else {
        return (target_root, Some(disabled_target_root));
    };
    (
        target_root.join(relative_parent),
        Some(disabled_target_root.join(relative_parent)),
    )
}

fn find_existing_install_target<'a>(
    mods: &'a [ModEntry],
    game_id: &str,
    update_target_mod_id: Option<&str>,
    active_target: &Path,
    disabled_target: Option<&Path>,
) -> Option<&'a ModEntry> {
    mods.iter().find(|mod_entry| {
        mod_entry.game_id == game_id
            && update_target_mod_id.is_none_or(|target_id| mod_entry.id == target_id)
            && (HestiaApp::install_path_matches_mod_root(active_target, &mod_entry.root_path)
                || disabled_target.is_some_and(|path| {
                    HestiaApp::install_path_matches_mod_root(path, &mod_entry.root_path)
                }))
    })
}

fn update_folder_name_at_install(
    queued: &str,
    current: &str,
    wanted: Option<&str>,
    target_is_framework: bool,
    name_taken: impl Fn(&str) -> bool,
) -> String {
    let Some(wanted) = wanted else {
        return current.to_string();
    };
    let keeps_current = current != queued
        || target_is_framework
        || wanted.to_lowercase() == current.to_lowercase()
        || importing::validate_install_folder_name(wanted).is_err()
        || name_taken(wanted);
    if keeps_current {
        current.to_string()
    } else {
        wanted.to_string()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct UpdateFolderAtInstall {
    queued: String,
    current: String,
    install: String,
}

impl UpdateFolderAtInstall {
    fn names_the_target(&self, name: &str) -> bool {
        name == self.queued || name == self.current
    }

    fn names_for_lookup(&self, names: &[String]) -> Vec<String> {
        names
            .iter()
            .map(|name| {
                if self.names_the_target(name) {
                    self.current.clone()
                } else {
                    name.clone()
                }
            })
            .collect()
    }

    fn names_for_install(&self, names: &[String]) -> Vec<String> {
        names
            .iter()
            .map(|name| {
                if self.names_the_target(name) {
                    self.install.clone()
                } else {
                    name.clone()
                }
            })
            .collect()
    }

    fn rename(&self) -> Option<importing::UpdateFolderRename> {
        (self.install != self.current).then(|| importing::UpdateFolderRename {
            from: self.current.clone(),
            to: self.install.clone(),
        })
    }
}

fn install_targets_active_mod(
    mods: &[ModEntry],
    game_id: &str,
    update_target_mod_id: Option<&str>,
    target_root: &Path,
    disabled_target_root: Option<&Path>,
    allow_disabled_identity_override: bool,
    preferred_names: &[String],
) -> bool {
    let active_mod_matches_path = |target_path: &Path| {
        mods.iter().any(|mod_entry| {
            mod_entry.game_id == game_id
                && mod_entry.status == ModStatus::Active
                && HestiaApp::install_path_matches_mod_root(target_path, &mod_entry.root_path)
        })
    };

    if let Some(target_id) = update_target_mod_id {
        if let Some(target) = mods
            .iter()
            .find(|mod_entry| mod_entry.game_id == game_id && mod_entry.id == target_id)
        {
            return preferred_names.iter().any(|preferred_name| {
                let active_target_path = target_root.join(preferred_name);
                let disabled_identity_matches_name = allow_disabled_identity_override
                    && target.status == ModStatus::Disabled
                    && disabled_target_root.is_some_and(|root| {
                        let disabled_target_path = root.join(preferred_name);
                        HestiaApp::install_path_matches_mod_root(
                            &disabled_target_path,
                            &target.root_path,
                        )
                    });
                !disabled_identity_matches_name
                    && active_mod_matches_path(&active_target_path)
            });
        }
    }

    preferred_names.iter().any(|preferred_name| {
        active_mod_matches_path(&target_root.join(preferred_name))
    })
}

impl HestiaApp {
    fn consume_install_events(&mut self) {
        while let Ok(event) = self.install_event_rx.try_recv() {
            match event {
                InstallEvent::InspectReady {
                    job_id,
                    inspection,
                    gb_profile,
                    framework_scans,
                } => {
                    if !self.install_inflight.contains_key(&job_id) {
                        continue;
                    }
                    self.framework_review_arrived(
                        PendingImport {
                            job_id,
                            inspection,
                            gb_profile,
                        },
                        framework_scans,
                    );
                }
                InstallEvent::FrameworkPartsSplit {
                    job_id,
                    inspection,
                    children,
                } => self.framework_parts_split(job_id, inspection, children),
                InstallEvent::InspectFailed { job_id, error } => {
                    let Some(current) = self.install_inflight.remove(&job_id) else {
                        continue;
                    };
                    self.pending_browse_install_meta.remove(&job_id);
                    Self::cleanup_runtime_temp_for_source(&current.source);
                    self.mark_usage_counters_dirty();
                    self.pending_browse_install_safety.remove(&job_id);
                    let name =
                        Self::import_source_path(&current.source).display().to_string();
                    if self.install_batch_active {
                        self.install_batch_stats.failed += 1;
                    }
                    self.report_error_message(
                        self.text().install_inspection_failed(&name, &error),
                        Some(self.text().install_failed()),
                    );
                    self.update_task_status(job_id, TaskStatus::Failed);
                }
                InstallEvent::InstallDone {
                    job_id,
                    installed_paths,
                    installed_candidate_labels,
                    gb_profile,
                    rel_paths,
                    imported_archive_md5,
                } => {
                    self.pending_known_installed_paths
                        .extend(installed_paths.iter().cloned());
                    let pending_meta = self.pending_browse_install_meta.remove(&job_id);
                    let install_game_id = self
                        .install_inflight
                        .get(&job_id)
                        .map(|job| job.game_id.clone());
                    let pending_unsafe = self
                        .pending_browse_install_safety
                        .remove(&job_id)
                        .unwrap_or(false);
                    let install_state = self
                        .install_inflight
                        .get(&job_id)
                        .map(|job| job.install_state)
                        .unwrap_or_default();
                    let preserve_existing_state = self
                        .install_inflight
                        .get(&job_id)
                        .is_some_and(|job| job.preserve_existing_state);
                    let preserved_states = self
                        .install_inflight
                        .get(&job_id)
                        .map(|job| job.preserved_states.clone())
                        .unwrap_or_default();
                    let target_category_id = self
                        .install_inflight
                        .get(&job_id)
                        .and_then(|job| job.category_id.clone());
                    self.follow_update_folder_rename(
                        job_id,
                        pending_meta
                            .as_ref()
                            .and_then(|meta| meta.update_target_mod_id.as_deref()),
                        &installed_paths,
                    );
                    self.apply_pending_update_source_metadata_before_refresh(
                        pending_meta.as_ref(),
                        gb_profile.as_deref(),
                    );
                    if let Some(task) = self.state.tasks.iter_mut().find(|t| t.id == job_id) {
                        task.total_size =
                            self.install_inflight
                                .get(&job_id)
                                .and_then(|job| match &job.source {
                                    ImportSource::Archive(path) => {
                                        importing::archive_source_total_size(path)
                                    }
                                    ImportSource::Folder(_) => None,
                                });
                    }
                    if let Some(current) = self.install_inflight.remove(&job_id) {
                        Self::cleanup_runtime_temp_for_source(&current.source);
                        self.mark_usage_counters_dirty();
                    }
                    self.pending_install_finalize.insert(
                        job_id,
                        PendingInstallFinalize {
                            installed_paths,
                            installed_candidate_labels,
                            gb_profile,
                            rel_paths,
                            pending_meta,
                            pending_unsafe,
                            install_state,
                            preserve_existing_state,
                            preserved_states,
                            target_category_id,
                            imported_archive_md5,
                        },
                    );
                    if self.install_batch_active {
                        self.install_batch_stats.installed += 1;
                    }
                    if let Some(game_id) = install_game_id {
                        self.queue_game_refresh(game_id);
                    }
                    self.update_task_status(job_id, TaskStatus::Completed);
                }
                InstallEvent::InstallFailed {
                    job_id,
                    preferred_name,
                    error,
                } => {
                    self.follow_update_folder_rename_after_unfinished_install(job_id);
                    self.mod_image_sync_inflight.remove(&job_id);
                    self.pending_browse_install_meta.remove(&job_id);
                    if let Some(current) = self.install_inflight.remove(&job_id) {
                        Self::cleanup_runtime_temp_for_source(&current.source);
                        self.mark_usage_counters_dirty();
                    }
                    self.pending_browse_install_safety.remove(&job_id);
                    if self.install_batch_active {
                        self.install_batch_stats.failed += 1;
                    }
                    self.report_error_message(
                        self.text().install_failed_for(&preferred_name, &error),
                        Some(self.text().install_failed()),
                    );
                    self.update_task_status(job_id, TaskStatus::Failed);
                }
                InstallEvent::SyncImagesDone {
                    _job_id: job_id,
                    mod_entry_id,
                    profile,
                    rel_paths,
                    profile_cached_at,
                } => {
                    self.mod_image_sync_inflight.remove(&job_id);
                    self.apply_mod_sync_result(
                        &mod_entry_id,
                        *profile,
                        rel_paths,
                        profile_cached_at,
                    );
                }
                InstallEvent::SyncImagesCover {
                    mod_entry_id,
                    cover_rel_path,
                } => {
                    self.apply_mod_sync_cover(&mod_entry_id, &cover_rel_path);
                }
                InstallEvent::ThaliaBundlePrepared {
                    job_id,
                    root,
                    folders,
                } => self.thalia_bundle_prepared(job_id, root, folders),
                InstallEvent::ThaliaBundlePrepareFailed { job_id, failure } => {
                    self.thalia_bundle_prepare_failed(job_id, failure);
                }
                InstallEvent::InstallCanceled { job_id } => {
                    self.follow_update_folder_rename_after_unfinished_install(job_id);
                    self.pending_browse_install_meta.remove(&job_id);
                    if self.install_batch_active {
                        self.install_batch_stats.skipped += 1;
                    }
                    self.pending_browse_install_safety.remove(&job_id);
                    self.update_task_status(job_id, TaskStatus::Canceled);
                    self.set_message_ok(self.text().install_canceled_label());
                    if let Some(current) = self.install_inflight.remove(&job_id) {
                        Self::cleanup_runtime_temp_for_source(&current.source);
                        self.mark_usage_counters_dirty();
                    }
                }
            }
        }
    }

    fn begin_import(&mut self, job: InstallJob) -> Result<()> {
        let gb_profile = if let Some(meta) = self.pending_browse_install_meta.get(&job.id) {
            self.browse_state
                .details
                .get(&meta.mod_id)
                .map(|d| Box::new(d.profile.clone()))
                .or_else(|| self.retry_profile_for_task(job.id))
        } else {
            None
        };
        self.install_request_tx
            .send(InstallRequest::Inspect {
                job_id: job.id,
                game_id: job.game_id.clone(),
                source: job.source.clone(),
                gb_profile,
                framework_context: self.framework_install_context(&job.game_id),
            })
            .map_err(|_| anyhow!("failed to queue install"))?;
        Ok(())
    }

    fn commit_import(
        &mut self,
        job_id: u64,
        candidate_indices: Vec<usize>,
        choice: ConflictChoice,
        target_root: PathBuf,
        gb_profile: Option<Box<gamebanana::ProfileResponse>>,
        preferred_names: Vec<String>,
    ) {
        let Some(job) = self.install_inflight.get(&job_id).cloned() else {
            return;
        };
        let game_backend = self
            .state
            .games
            .iter()
            .find(|game| game.definition.id == job.game_id)
            .map(|game| game.definition.backend)
            .unwrap_or_default();
        let disabled_target_root = if game_backend == GameBackend::UnrealEngine {
            self.state
                .games
                .iter()
                .find(|game| game.definition.id == job.game_id)
                .and_then(|game| {
                    game.disabled_mods_path(self.state.static_prefs.use_default_mods_path)
                })
        } else {
            None
        };
        let (rebased_target_root, disabled_target_root) = self.update_target_roots_for_job(
            job_id,
            target_root,
            disabled_target_root,
        );
        let target_root = rebased_target_root;
        let update_target_mod_id = self
            .pending_browse_install_meta
            .get(&job_id)
            .and_then(|meta| meta.update_target_mod_id.clone());
        let explicit_resolution = self
            .pending_browse_install_meta
            .get(&job_id)
            .and_then(|meta| meta.explicit_resolution);
        let explicit_source = self
            .pending_browse_install_meta
            .get(&job_id)
            .map(|meta| (meta.mod_id, meta.is_tool));
        let explicit_target_valid = update_target_mod_id.as_deref().is_some_and(|target_id| {
            self.state.mods.iter().any(|mod_entry| {
                mod_entry.id == target_id
                    && mod_entry.game_id == job.game_id
                    && (mod_entry.status == ModStatus::Archived || mod_entry.root_path.exists())
                    && explicit_source.is_some_and(|(mod_id, is_tool)| {
                        mod_entry
                            .source
                            .as_ref()
                            .and_then(|source| source.gamebanana.as_ref())
                            .is_some_and(|link| {
                                link.mod_id == mod_id
                                    && gamebanana::is_tool_url(&link.url) == is_tool
                            })
                    })
            })
        });
        if matches!(
            explicit_resolution,
            Some(ImportResolution::Replace | ImportResolution::Merge)
        ) && !explicit_target_valid
        {
            let _ = self.install_request_tx.send(InstallRequest::Drop { job_id });
            self.pending_imports.retain(|pending| pending.job_id != job_id);
            self.pending_conflicts
                .retain(|conflict| conflict.job_id != job_id);
            self.pending_browse_install_meta.remove(&job_id);
            self.pending_browse_install_safety.remove(&job_id);
            if let Some(current) = self.install_inflight.remove(&job_id) {
                Self::cleanup_runtime_temp_for_source(&current.source);
                self.mark_usage_counters_dirty();
            }
            if self.install_batch_active {
                self.install_batch_stats.failed += 1;
            }
            self.report_warn(
                self.text().file_review_target_changed(),
                Some(self.text().update_unavailable()),
            );
            self.update_task_status(job_id, TaskStatus::Failed);
            return;
        }
        let update_folder = self.update_folder_at_install(
            job_id,
            &job.game_id,
            &target_root,
            disabled_target_root.as_deref(),
        );
        let lookup_names = update_folder.as_ref().map_or_else(
            || preferred_names.clone(),
            |update_folder| update_folder.names_for_lookup(&preferred_names),
        );
        let install_names = update_folder.as_ref().map_or_else(
            || preferred_names.clone(),
            |update_folder| update_folder.names_for_install(&preferred_names),
        );
        let update_folder_rename = update_folder
            .as_ref()
            .filter(|_| matches!(choice, ConflictChoice::Replace | ConflictChoice::Merge))
            .and_then(UpdateFolderAtInstall::rename);
        if self.install_commit_touches_locked_active_mod(
            job_id,
            choice,
            &target_root,
            &lookup_names,
            disabled_target_root.as_deref(),
            update_target_mod_id.as_deref(),
        ) {
            self.cancel_install_job_as_locked(job_id);
            return;
        }
        let preserved_states = if job.preserve_existing_state
            && matches!(choice, ConflictChoice::Replace | ConflictChoice::Merge)
        {
            lookup_names
                .iter()
                .zip(&install_names)
                .filter_map(|(lookup_name, install_name)| {
                    let target_path = target_root.join(lookup_name);
                    let disabled_target_path = disabled_target_root
                        .as_ref()
                        .map(|root| root.join(lookup_name));
                    let status = find_existing_install_target(
                        &self.state.mods,
                        &job.game_id,
                        update_target_mod_id.as_deref(),
                        &target_path,
                        disabled_target_path.as_deref(),
                    )?
                    .status
                    .clone();
                    let landing_names = std::iter::once(install_name)
                        .chain((lookup_name != install_name).then_some(lookup_name));
                    Some(
                        landing_names
                            .flat_map(|name| {
                                std::iter::once(target_root.join(name)).chain(
                                    disabled_target_root.as_ref().map(|root| root.join(name)),
                                )
                            })
                            .map(|path| (path, status.clone()))
                            .collect::<Vec<_>>(),
                    )
                })
                .flatten()
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let candidate_install_states = install_names
            .iter()
            .take(candidate_indices.len())
            .map(|preferred_name| {
                let target_path = target_root.join(preferred_name);
                let preserved = preserved_states
                    .iter()
                    .find(|(path, _)| Self::install_path_matches_mod_root(&target_path, path))
                    .map(|(_, status)| status.clone());
                initial_candidate_install_status(job.install_state, preserved)
            })
            .collect::<Vec<_>>();
        if let Some(current) = self.install_inflight.get_mut(&job_id) {
            current.preserved_states = preserved_states.clone();
        }
        if self.thalia_bundle_target_changed_before_install(job_id) {
            let _ = self.install_request_tx.send(InstallRequest::Drop { job_id });
            self.pending_imports.retain(|pending| pending.job_id != job_id);
            self.pending_conflicts
                .retain(|conflict| conflict.job_id != job_id);
            self.pending_browse_install_meta.remove(&job_id);
            self.pending_browse_install_safety.remove(&job_id);
            if let Some(current) = self.install_inflight.remove(&job_id) {
                Self::cleanup_runtime_temp_for_source(&current.source);
                self.mark_usage_counters_dirty();
            }
            if self.install_batch_active {
                self.install_batch_stats.failed += 1;
            }
            self.update_task_status(job_id, TaskStatus::Failed);
            return;
        }
        if matches!(choice, ConflictChoice::Replace | ConflictChoice::Merge) {
            if let Err(err) = self.preserve_existing_install_metadata(
                &job.game_id,
                &target_root,
                disabled_target_root.as_deref(),
                update_target_mod_id.as_deref(),
                &lookup_names,
                game_backend,
            ) {
                let _ = self.install_request_tx.send(InstallRequest::Drop { job_id });
                self.pending_imports.retain(|pending| pending.job_id != job_id);
                self.pending_conflicts
                    .retain(|conflict| conflict.job_id != job_id);
                if let Some(current) = self.install_inflight.remove(&job_id) {
                    Self::cleanup_runtime_temp_for_source(&current.source);
                    self.mark_usage_counters_dirty();
                }
                if self.install_batch_active {
                    self.install_batch_stats.failed += 1;
                }
                self.report_error_message(
                    format!("could not preserve existing mod metadata: {err:#}"),
                    Some(self.text().install_failed()),
                );
                self.update_task_status(job_id, TaskStatus::Failed);
                return;
            }
        }
        if game_backend == GameBackend::Xxmi
            && update_folder_rename.is_some()
            && let Some(target_id) = update_target_mod_id.as_deref()
        {
            self.anchor_xxmi_settings_before_update_rename(&job.game_id, target_id);
        }
        if let Some(current) = self.install_inflight.get_mut(&job_id) {
            current.update_folder_rename = update_folder_rename.clone();
        }
        let archive_to_fingerprint = imported_archive_to_fingerprint(
            &job.source,
            choice,
            self.pending_browse_install_meta.contains_key(&job_id)
                || self.frameworks.arrivals.contains_key(&job_id),
        );
        if self
            .install_request_tx
            .send(InstallRequest::Install {
                job_id,
                candidate_indices,
                candidate_install_states,
                preferred_names: install_names.clone(),
                choice,
                target_root,
                game_backend,
                disabled_target_root,
                gb_profile,
                expected_manifest: self.thalia_bundle_manifests.remove(&job_id),
                archive_to_fingerprint,
                update_folder_rename,
            })
            .is_err()
        {
            let first_name = install_names.first().cloned().unwrap_or_else(|| "mod".to_string());
            if self.install_batch_active {
                self.install_batch_stats.failed += 1;
            }
            self.report_error_message(
                self.text().install_dispatch_failed(&first_name),
                Some(self.text().install_failed()),
            );
            self.update_task_status(job_id, TaskStatus::Failed);
            if let Some(current) = self.install_inflight.remove(&job_id) {
                Self::cleanup_runtime_temp_for_source(&current.source);
            }
        }
    }

    fn keep_existing_thalia_separate_copy(&mut self, job_id: u64, folder_name: &str) {
        let _ = self.install_request_tx.send(InstallRequest::Drop { job_id });
        self.pending_browse_install_meta.remove(&job_id);
        self.pending_browse_install_safety.remove(&job_id);
        if let Some(current) = self.install_inflight.remove(&job_id) {
            Self::cleanup_runtime_temp_for_source(&current.source);
            self.mark_usage_counters_dirty();
        }
        if self.install_batch_active {
            self.install_batch_stats.skipped += 1;
        }
        if let Some(bundle) = self
            .thalia_install_bundles
            .iter_mut()
            .find(|bundle| bundle.members.contains(&job_id))
        {
            bundle.finished.insert(job_id);
        }
        self.set_message_ok(self.text().thalia_required_copy_kept(folder_name));
        self.update_task_status(job_id, TaskStatus::Completed);
    }

    fn installed_folder_with_same_namespaces(
        &mut self,
        game_id: &str,
        extracted_root: &Path,
    ) -> Option<String> {
        let wanted = xxmi_persist::explicit_namespace_prefixes_for_mod_root(extracted_root);
        if wanted.is_empty() {
            return None;
        }
        let same_set = |a: &[String], b: &[String]| {
            a.len() == b.len()
                && a.iter().all(|prefix| {
                    b.iter()
                        .any(|other| xxmi_persist::namespace_prefixes_equal(prefix, other))
                })
        };
        let mods: Vec<_> = self
            .state
            .mods
            .iter()
            .filter(|mod_entry| mod_entry.game_id == game_id)
            .map(|mod_entry| {
                (
                    mod_entry.id.clone(),
                    mod_entry.root_path.clone(),
                    mod_entry.ini_hash.clone(),
                    mod_entry.content_mtime,
                )
            })
            .collect();
        for (mod_id, root_path, ini_hash, content_mtime) in mods {
            let prefixes = self.explicit_namespace_prefixes_for_mod_cached(
                &mod_id,
                &root_path,
                &ini_hash,
                content_mtime,
            );
            if same_set(&wanted, &prefixes) {
                return root_path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
            }
        }
        None
    }

    fn preserve_existing_install_metadata(
        &mut self,
        game_id: &str,
        target_root: &Path,
        disabled_target_root: Option<&Path>,
        update_target_mod_id: Option<&str>,
        preferred_names: &[String],
        backend: GameBackend,
    ) -> Result<()> {
        let mut existing_ids = HashSet::new();
        for preferred_name in preferred_names {
            let active_target = target_root.join(preferred_name);
            let disabled_target = disabled_target_root.map(|root| root.join(preferred_name));
            if let Some(mod_entry) = find_existing_install_target(
                &self.state.mods,
                game_id,
                update_target_mod_id,
                &active_target,
                disabled_target.as_deref(),
            ) {
                existing_ids.insert(mod_entry.id.clone());
            }
        }
        for mod_id in existing_ids {
            let Some(mod_entry) = self.state.mods.iter_mut().find(|entry| entry.id == mod_id) else {
                continue;
            };
            match backend {
                GameBackend::Xxmi => xxmi::save_mod_metadata(mod_entry),
                GameBackend::UnrealEngine => unrealengine::write_portable_metadata(mod_entry),
            }
            .map_err(|err| anyhow!("{} ({}): {err:#}", mod_entry.folder_name, mod_entry.root_path.display()))?;
        }
        Ok(())
    }

    fn install_commit_touches_locked_active_mod(
        &self,
        job_id: u64,
        choice: ConflictChoice,
        target_root: &Path,
        preferred_names: &[String],
        disabled_target_root: Option<&Path>,
        update_target_mod_id: Option<&str>,
    ) -> bool {
        if !matches!(choice, ConflictChoice::Replace | ConflictChoice::Merge) {
            return false;
        }
        let Some(job) = self.install_inflight.get(&job_id) else {
            return false;
        };
        let Some(game) = self
            .state
            .games
            .iter()
            .find(|game| game.definition.id == job.game_id)
        else {
            return false;
        };
        if !game.is_unreal_engine() || !self.game_process_running(game) {
            return false;
        }

        install_targets_active_mod(
            &self.state.mods,
            &job.game_id,
            update_target_mod_id,
            target_root,
            disabled_target_root,
            job.preserve_existing_state || job.install_state == ModInstallState::Disabled,
            preferred_names,
        )
    }

    fn existing_install_target(
        &self,
        game: &GameInstall,
        preferred_name: &str,
        job_id: u64,
    ) -> Option<PathBuf> {
        if let Some(meta) = self.pending_browse_install_meta.get(&job_id)
            && meta.game_id == game.definition.id
            && let Some(target_id) = meta.update_target_mod_id.as_deref()
            && let Some(target) = self.state.mods.iter().find(|mod_entry| {
                mod_entry.id == target_id && mod_entry.game_id == game.definition.id
            })
        {
            if target.status == ModStatus::Archived || target.root_path.exists() {
                return Some(target.root_path.clone());
            }
        }

        let active_target = game
            .mods_path(self.state.static_prefs.use_default_mods_path)?
            .join(preferred_name);
        if active_target.exists() {
            return Some(active_target);
        }
        if let Some(disabled_target) = game
            .disabled_mods_path(self.state.static_prefs.use_default_mods_path)
            .map(|root| root.join(preferred_name))
            .filter(|path| path.exists())
        {
            return Some(disabled_target);
        }

        None
    }

    fn update_target_roots_for_job(
        &self,
        job_id: u64,
        target_root: PathBuf,
        disabled_target_root: Option<PathBuf>,
    ) -> (PathBuf, Option<PathBuf>) {
        let Some(meta) = self.pending_browse_install_meta.get(&job_id) else {
            return (target_root, disabled_target_root);
        };
        let Some(backend) = self
            .state
            .games
            .iter()
            .find(|game| game.definition.id == meta.game_id)
            .map(|game| game.definition.backend)
        else {
            return (target_root, disabled_target_root);
        };
        update_target_roots_for_existing_mod(
            target_root,
            disabled_target_root,
            &self.state.mods,
            &meta.game_id,
            meta.update_target_mod_id.as_deref(),
            backend,
        )
    }

    fn update_folder_at_install(
        &self,
        job_id: u64,
        game_id: &str,
        target_root: &Path,
        disabled_target_root: Option<&Path>,
    ) -> Option<UpdateFolderAtInstall> {
        let meta = self.pending_browse_install_meta.get(&job_id)?;
        let target_id = meta.update_target_mod_id.as_deref()?;
        let queued = meta.update_folder_name.clone()?;
        let target = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == target_id && mod_entry.game_id == game_id)?;
        let current = target.root_path.file_name()?.to_string_lossy().into_owned();
        let folder_can_move = target.status != ModStatus::Archived && target.root_path.is_dir();
        let install = update_folder_name_at_install(
            &queued,
            &current,
            meta.folder_name_after_update
                .as_deref()
                .filter(|_| folder_can_move),
            mod_framework_record(target).is_some(),
            |name| {
                target_root.join(name).exists()
                    || disabled_target_root.is_some_and(|root| root.join(name).exists())
            },
        );
        Some(UpdateFolderAtInstall {
            queued,
            current,
            install,
        })
    }

    fn follow_update_folder_rename(
        &mut self,
        job_id: u64,
        update_target_mod_id: Option<&str>,
        installed_paths: &[PathBuf],
    ) -> bool {
        let Some(job) = self.install_inflight.get(&job_id) else {
            return false;
        };
        let (Some(rename), Some(target_id)) = (job.update_folder_rename.clone(), update_target_mod_id)
        else {
            return false;
        };
        let game_id = job.game_id.clone();
        let Some(target) = self
            .state
            .mods
            .iter_mut()
            .find(|mod_entry| mod_entry.id == target_id && mod_entry.game_id == game_id)
        else {
            return false;
        };
        let renamed_name = std::ffi::OsStr::new(rename.to.as_str());
        let Some(renamed_path) = installed_paths
            .iter()
            .find(|path| path.file_name() == Some(renamed_name))
            .cloned()
            .or_else(|| {
                let moved = target.root_path.with_file_name(renamed_name);
                (!target.root_path.exists() && moved.is_dir()).then_some(moved)
            })
        else {
            return false;
        };
        target.root_path = renamed_path;
        target.folder_name = rename.to;
        true
    }

    fn follow_update_folder_rename_after_unfinished_install(&mut self, job_id: u64) {
        let update_target_mod_id = self
            .pending_browse_install_meta
            .get(&job_id)
            .and_then(|meta| meta.update_target_mod_id.clone());
        if !self.follow_update_folder_rename(job_id, update_target_mod_id.as_deref(), &[]) {
            return;
        }
        if let Some(game_id) = self.install_inflight.get(&job_id).map(|job| job.game_id.clone()) {
            self.queue_game_refresh(game_id);
        }
    }

    fn anchor_xxmi_settings_before_update_rename(&mut self, game_id: &str, mod_id: &str) {
        let Some(game) = self
            .state
            .games
            .iter()
            .find(|game| game.definition.id == game_id)
            .cloned()
        else {
            return;
        };
        let Some(mut tx) = self.begin_xxmi_persist_tx(&game) else {
            return;
        };
        if let Some(mod_entry) = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_id && mod_entry.game_id == game_id)
        {
            xxmi_persist_scan_step(&mut tx, mod_entry);
        }
        self.finish_xxmi_persist_tx(&game, Some(tx), None);
    }

    fn cancel_install_job_as_locked(&mut self, job_id: u64) {
        let _ = self.install_request_tx.send(InstallRequest::Drop { job_id });
        self.pending_imports.retain(|pending| pending.job_id != job_id);
        self.pending_conflicts
            .retain(|conflict| conflict.job_id != job_id);
        if let Some(current) = self.install_inflight.remove(&job_id) {
            Self::cleanup_runtime_temp_for_source(&current.source);
            self.mark_usage_counters_dirty();
        }
        if self.install_batch_active {
            self.install_batch_stats.skipped += 1;
        }
        self.update_task_status(job_id, TaskStatus::Canceled);
        self.report_skipped_locked_mods();
    }

    fn enqueue_install_sources(&mut self, sources: Vec<ImportSource>) {
        let state = self.state.static_prefs.mod_install_state;
        self.enqueue_install_sources_with_state_and_preserve(sources, state, true);
    }

    fn enqueue_install_sources_with_state(
        &mut self,
        sources: Vec<ImportSource>,
        state: ModInstallState,
    ) {
        self.enqueue_install_sources_with_state_and_preserve(sources, state, false);
    }

    fn enqueue_install_sources_with_state_and_preserve(
        &mut self,
        sources: Vec<ImportSource>,
        install_state: ModInstallState,
        preserve_existing_state: bool,
    ) {
        if sources.is_empty() {
            return;
        }
        let Some(game_id) = self.selected_game().map(|game| game.definition.id.clone()) else {
            self.report_warn(self.text().select_game_first(), None);
            return;
        };
        if self.folder_batch_game_busy(&game_id) {
            self.report_warn(self.text().folder_batch_busy_tooltip(), None);
            return;
        }
        if !self.install_batch_active {
            self.install_batch_stats = InstallBatchStats::default();
            self.install_batch_active = true;
        }

        let target_category_id = if self.current_view == ViewMode::Library
            && self.state.static_prefs.effective_library_group_mode() == LibraryGroupMode::Category
            && self.state.static_prefs.effective_library_category_display_mode()
                == LibraryCategoryDisplayMode::Folders
        {
            self.selected_category_folder_id.clone()
        } else {
            None
        };

        let mut added_any = false;
        for source in sources {
            let source = match source {
                ImportSource::Archive(path) => {
                    let path = importing::resolve_split_archive(&path).unwrap_or(path);
                    ImportSource::Archive(path)
                }
                other => other,
            };
            if !self.selected_game_can_install_mods() {
                self.report_warn(
                    self.selected_game_mod_setup_message(),
                    Some(self.text().install_unavailable()),
                );
                return;
            }
            let path = Self::import_source_path(&source);
            let already_in_queue = self
                .install_queue
                .iter()
                .any(|item| Self::import_source_path(&item.source) == path);
            let is_inflight = self
                .install_inflight
                .values()
                .any(|item| Self::import_source_path(&item.source) == path);
            if already_in_queue || is_inflight {
                self.install_batch_stats.skipped += 1;
                continue;
            }
            let job = InstallJob {
                id: self.install_next_job_id,
                game_id: game_id.clone(),
                source,
                title: None,
                reuse_existing_task: false,
                install_state,
                preserve_existing_state,
                preserved_states: Vec::new(),
                category_id: target_category_id.clone(),
                update_folder_rename: None,
            };
            self.install_next_job_id = self.install_next_job_id.wrapping_add(1);
            self.install_queue.push_back(job.clone());
            self.add_install_task(&job);
            added_any = true;
        }
        if added_any {
            self.state.show_tasks = true;
            self.tasks_window_nonce = self.tasks_window_nonce.wrapping_add(1);
            self.tasks_force_default_pos = true;
            self.save_state();
        }
    }

    fn enqueue_install_source_for_existing_task(
        &mut self,
        task_id: u64,
        game_id: String,
        title: String,
        source: ImportSource,
    ) {
        if !self.install_batch_active {
            self.install_batch_stats = InstallBatchStats::default();
            self.install_batch_active = true;
        }
        if !self.game_can_install_mods(&game_id) {
            self.report_warn(
                self.game_mod_setup_message(&game_id),
                Some(self.text().install_unavailable()),
            );
            self.update_task_status(task_id, TaskStatus::Failed);
            return;
        }
        let (install_state, preserve_existing_state) = self
            .pending_browse_install_meta
            .get(&task_id)
            .map(|meta| (meta.install_state, meta.preserve_existing_state))
            .unwrap_or((self.state.static_prefs.mod_install_state, true));
        let job = InstallJob {
            id: task_id,
            game_id,
            source,
            title: Some(title),
            reuse_existing_task: true,
            install_state,
            preserve_existing_state,
            preserved_states: Vec::new(),
            category_id: None,
            update_folder_rename: None,
        };
        self.install_queue.push_back(job.clone());
        self.add_install_task(&job);
    }

    fn process_install_queue(&mut self) {
        if !self.install_batch_active {
            return;
        }
        let max_parallel = self.max_parallel_installs();
        let mut held_jobs = Vec::new();
        while self
            .install_inflight
            .len()
            .saturating_sub(self.framework_parked_job_count())
            < max_parallel
        {
            let Some(job) = self.install_queue.pop_front() else { break; };
            if self.folder_batch_game_busy(&job.game_id) {
                self.install_queue.push_front(job);
                break;
            }
            if self.explicit_review_group_is_inflight(&job)
                || self.earlier_update_of_same_mod_unfinished(&job)
            {
                held_jobs.push(job);
                continue;
            }
            let path_label = Self::import_source_path(&job.source).display().to_string();
            self.install_inflight.insert(job.id, job.clone());
            self.update_task_status(job.id, TaskStatus::Installing);
            match self.begin_import(job.clone()) {
                Ok(()) => {}
                Err(err) => {
                    self.install_batch_stats.failed += 1;
                    self.report_error_message(
                        self.text().install_start_failed(&path_label, &format!("{err:#}")),
                        Some(self.text().install_failed()),
                    );
                    self.update_task_status(job.id, TaskStatus::Failed);
                    if let Some(current) = self.install_inflight.remove(&job.id) {
                        Self::cleanup_runtime_temp_for_source(&current.source);
                    }
                }
            }
        }
        for job in held_jobs.into_iter().rev() {
            self.install_queue.push_front(job);
        }

        if self.install_queue.is_empty() && self.install_inflight.is_empty() {
            self.install_batch_active = false;
            self.install_batch_stats = InstallBatchStats::default();
        }
    }

    fn explicit_review_group_is_inflight(&self, job: &InstallJob) -> bool {
        let Some(meta) = self.pending_browse_install_meta.get(&job.id) else {
            return false;
        };
        if meta.explicit_resolution.is_none() {
            return false;
        }
        self.install_inflight.values().any(|inflight| {
            self.pending_browse_install_meta
                .get(&inflight.id)
                .is_some_and(|other| {
                    other.explicit_resolution.is_some()
                        && other.game_id == meta.game_id
                        && other.mod_id == meta.mod_id
                        && other.is_tool == meta.is_tool
                })
        })
    }

    fn job_updates_same_mod(&self, job_id: u64, other_meta: &PendingBrowseInstallMeta) -> bool {
        self.pending_browse_install_meta
            .get(&job_id)
            .is_some_and(|meta| {
                meta.update_target_mod_id.is_some()
                    && meta.game_id == other_meta.game_id
                    && meta.update_target_mod_id == other_meta.update_target_mod_id
            })
    }

    fn earlier_update_of_same_mod_unfinished(&self, job: &InstallJob) -> bool {
        let installing = self.install_inflight.keys().any(|other| {
            *other != job.id
                && self
                    .pending_browse_install_meta
                    .get(other)
                    .is_some_and(|other_meta| self.job_updates_same_mod(job.id, other_meta))
        });
        let refresh_still_coming =
            self.refresh_inflight || self.refresh_pending_selected_game.is_some();
        let finalizing = refresh_still_coming
            && self.pending_install_finalize.values().any(|pending| {
                pending
                    .pending_meta
                    .as_ref()
                    .is_some_and(|other_meta| self.job_updates_same_mod(job.id, other_meta))
            });
        installing || finalizing
    }

    fn max_parallel_installs(&self) -> usize {
        FULL_IMAGE_LIMIT
    }
}

#[cfg(test)]
mod install_candidate_state_tests {
    use super::*;

    fn mod_entry(id: &str, game_id: &str, root_path: &str, status: ModStatus) -> ModEntry {
        ModEntry {
            id: id.to_string(),
            game_id: game_id.to_string(),
            folder_name: Path::new(root_path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("mod")
                .to_string(),
            root_path: PathBuf::from(root_path),
            status,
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
            source: None,
            update_state: Default::default(),
        }
    }

    #[test]
    fn preserved_replace_state_overrides_each_configured_choice() {
        for requested in [
            ModInstallState::Enabled,
            ModInstallState::Disabled,
            ModInstallState::Auto,
        ] {
            assert_eq!(
                initial_candidate_install_status(requested, Some(ModStatus::Active)),
                ModStatus::Active
            );
            assert_eq!(
                initial_candidate_install_status(requested, Some(ModStatus::Disabled)),
                ModStatus::Disabled
            );
            assert_eq!(
                initial_candidate_install_status(requested, Some(ModStatus::Archived)),
                ModStatus::Active
            );
        }
    }

    #[test]
    fn new_candidates_use_the_requested_staging_state() {
        assert_eq!(
            initial_candidate_install_status(ModInstallState::Enabled, None),
            ModStatus::Active
        );
        assert_eq!(
            initial_candidate_install_status(ModInstallState::Disabled, None),
            ModStatus::Disabled
        );
        assert_eq!(
            initial_candidate_install_status(ModInstallState::Auto, None),
            ModStatus::Disabled
        );
    }

    #[test]
    fn nested_xxmi_update_uses_the_exact_target_parent() {
        let mods = vec![
            mod_entry(
                "same-name-peer",
                "game",
                "Mods/Other/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "target",
                "game",
                "Mods/Ardelia/Outfit A",
                ModStatus::Active,
            ),
        ];

        assert_eq!(
            update_target_roots_for_existing_mod(
                PathBuf::from("Mods"),
                None,
                &mods,
                "game",
                Some("target"),
                GameBackend::Xxmi,
            )
            .0,
            PathBuf::from("Mods/Ardelia")
        );
    }

    #[test]
    fn nested_disabled_xxmi_update_uses_the_exact_target_parent() {
        let mods = vec![mod_entry(
            "target",
            "game",
            "Mods/Ardelia/Outfit A",
            ModStatus::Disabled,
        )];

        assert_eq!(
            update_target_roots_for_existing_mod(
                PathBuf::from("Mods"),
                None,
                &mods,
                "game",
                Some("target"),
                GameBackend::Xxmi,
            )
            .0,
            PathBuf::from("Mods/Ardelia")
        );
    }

    #[test]
    fn archived_target_keeps_parent_root_behavior() {
        let mods = vec![mod_entry(
            "archived",
            "game",
            "Mods_Archived/Ardelia/Outfit A",
            ModStatus::Archived,
        )];

        assert_eq!(
            update_target_roots_for_existing_mod(
                PathBuf::from("Mods"),
                None,
                &mods,
                "game",
                Some("archived"),
                GameBackend::UnrealEngine,
            )
            .0,
            PathBuf::from("Mods_Archived/Ardelia")
        );
    }

    #[test]
    fn ordinary_jobs_and_unreal_targets_keep_their_supplied_root() {
        let mods = vec![
            mod_entry(
                "unreal-active",
                "game",
                "Paks/Ardelia/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "unreal-disabled",
                "game",
                "Paks/~mods-disabledByHestia/Ardelia/Outfit B",
                ModStatus::Disabled,
            ),
        ];
        let supplied_root = PathBuf::from("Paks/~mods");

        assert_eq!(
            update_target_roots_for_existing_mod(
                supplied_root.clone(),
                None,
                &mods,
                "game",
                None,
                GameBackend::Xxmi,
            )
            .0,
            supplied_root
        );
        assert_eq!(
            update_target_roots_for_existing_mod(
                PathBuf::from("Paks/~mods"),
                None,
                &mods,
                "game",
                Some("unreal-active"),
                GameBackend::UnrealEngine,
            )
            .0,
            PathBuf::from("Paks/~mods")
        );
        assert_eq!(
            update_target_roots_for_existing_mod(
                PathBuf::from("Paks/~mods"),
                None,
                &mods,
                "game",
                Some("unreal-disabled"),
                GameBackend::UnrealEngine,
            )
            .0,
            PathBuf::from("Paks/~mods")
        );
    }

    #[test]
    fn nested_unreal_updates_rebase_paired_roots_by_exact_identity() {
        let mods = vec![
            mod_entry(
                "same-name-peer",
                "game",
                "Active/Other/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "same-id-other-game",
                "other-game",
                "Active/Ardelia/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "active-target",
                "game",
                "Active/Ardelia/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "disabled-target",
                "game",
                "Disabled/Ardelia/Outfit B",
                ModStatus::Disabled,
            ),
        ];
        let active_root = PathBuf::from("Active");
        let disabled_root = PathBuf::from("Disabled");

        assert_eq!(
            update_target_roots_for_existing_mod(
                active_root.clone(),
                Some(disabled_root.clone()),
                &mods,
                "game",
                Some("active-target"),
                GameBackend::UnrealEngine,
            ),
            (
                PathBuf::from("Active/Ardelia"),
                Some(PathBuf::from("Disabled/Ardelia")),
            )
        );
        assert_eq!(
            update_target_roots_for_existing_mod(
                active_root.clone(),
                Some(disabled_root.clone()),
                &mods,
                "game",
                Some("disabled-target"),
                GameBackend::UnrealEngine,
            ),
            (
                PathBuf::from("Active/Ardelia"),
                Some(PathBuf::from("Disabled/Ardelia")),
            )
        );
        assert_eq!(
            update_target_roots_for_existing_mod(
                active_root.clone(),
                Some(disabled_root.clone()),
                &mods,
                "game",
                None,
                GameBackend::UnrealEngine,
            ),
            (active_root, Some(disabled_root))
        );
    }

    #[test]
    fn exact_unreal_update_identity_wins_over_opposite_root_same_name() {
        let mods = vec![
            mod_entry(
                "active-peer",
                "game",
                "Active/Ardelia/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "disabled-target",
                "game",
                "Disabled/Ardelia/Outfit A",
                ModStatus::Disabled,
            ),
        ];
        let selected = find_existing_install_target(
            &mods,
            "game",
            Some("disabled-target"),
            Path::new("Active/Ardelia/Outfit A"),
            Some(Path::new("Disabled/Ardelia/Outfit A")),
        )
        .expect("the identity-targeted disabled mod should be selected");

        assert_eq!(selected.id, "disabled-target");
        assert_eq!(selected.status, ModStatus::Disabled);
    }

    #[test]
    fn disabled_identity_update_does_not_lock_against_active_same_name_peer() {
        let mods = vec![
            mod_entry(
                "active-peer",
                "game",
                "Active/Ardelia/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "disabled-target",
                "game",
                "Disabled/Ardelia/Outfit A",
                ModStatus::Disabled,
            ),
        ];

        assert!(!install_targets_active_mod(
            &mods,
            "game",
            Some("disabled-target"),
            Path::new("Active/Ardelia"),
            Some(Path::new("Disabled/Ardelia")),
            true,
            &["Outfit A".to_string()],
        ));
        assert!(install_targets_active_mod(
            &mods,
            "game",
            Some("disabled-target"),
            Path::new("Active/Ardelia"),
            Some(Path::new("Disabled/Ardelia")),
            false,
            &["Outfit A".to_string()],
        ));
    }

    #[test]
    fn disabled_identity_batch_still_locks_other_active_candidate() {
        let mods = vec![
            mod_entry(
                "active-peer",
                "game",
                "Active/Ardelia/Outfit B",
                ModStatus::Active,
            ),
            mod_entry(
                "disabled-target",
                "game",
                "Disabled/Ardelia/Outfit A",
                ModStatus::Disabled,
            ),
        ];

        assert!(install_targets_active_mod(
            &mods,
            "game",
            Some("disabled-target"),
            Path::new("Active/Ardelia"),
            Some(Path::new("Disabled/Ardelia")),
            true,
            &["Outfit A".to_string(), "Outfit B".to_string()],
        ));
    }

    #[test]
    fn active_identity_update_still_locks_its_exact_physical_target() {
        let mods = vec![
            mod_entry(
                "same-name-peer",
                "game",
                "Active/Ardelia/Outfit A",
                ModStatus::Active,
            ),
            mod_entry(
                "active-target",
                "game",
                "Active/Other/Outfit A",
                ModStatus::Active,
            ),
        ];

        assert!(install_targets_active_mod(
            &mods,
            "game",
            Some("active-target"),
            Path::new("Active/Other"),
            None,
            true,
            &["Outfit A".to_string()],
        ));
    }

    #[test]
    fn ordinary_unreal_conflict_still_locks_active_path() {
        let mods = vec![mod_entry(
            "active-mod",
            "game",
            "Active/Ardelia/Outfit A",
            ModStatus::Active,
        )];

        assert!(install_targets_active_mod(
            &mods,
            "game",
            None,
            Path::new("Active/Ardelia"),
            None,
            false,
            &["Outfit A".to_string()],
        ));
    }

    #[test]
    fn stale_identity_falls_back_to_active_path_protection() {
        let mods = vec![mod_entry(
            "active-peer",
            "game",
            "Active/Ardelia/Outfit A",
            ModStatus::Active,
        )];

        assert!(install_targets_active_mod(
            &mods,
            "game",
            Some("missing-target"),
            Path::new("Active/Ardelia"),
            None,
            false,
            &["Outfit A".to_string()],
        ));
    }

    #[test]
    fn renamed_identity_falls_back_to_active_path_protection() {
        let mods = vec![
            mod_entry(
                "renamed-target",
                "game",
                "Active/Ardelia/Renamed Outfit",
                ModStatus::Active,
            ),
            mod_entry(
                "active-peer",
                "game",
                "Active/Ardelia/Outfit A",
                ModStatus::Active,
            ),
        ];

        assert!(install_targets_active_mod(
            &mods,
            "game",
            Some("renamed-target"),
            Path::new("Active/Ardelia"),
            None,
            false,
            &["Outfit A".to_string()],
        ));
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn update_takes_the_new_name_when_the_folder_kept_its_queued_name() {
        assert_eq!(
            update_folder_name_at_install("Old", "Old", Some("New"), false, |_| false),
            "New"
        );
    }

    #[test]
    fn update_keeps_a_name_given_by_hand_after_it_was_queued() {
        assert_eq!(
            update_folder_name_at_install("Old", "Mine", Some("New"), false, |_| false),
            "Mine"
        );
    }

    #[test]
    fn update_keeps_the_current_name_when_the_new_name_is_taken() {
        assert_eq!(
            update_folder_name_at_install("Old", "Old", Some("New"), false, |name| name == "New"),
            "Old"
        );
    }

    #[test]
    fn update_keeps_the_current_name_when_only_letter_case_differs() {
        assert_eq!(
            update_folder_name_at_install("old name", "old name", Some("Old Name"), false, |_| false),
            "old name"
        );
    }

    #[test]
    fn update_keeps_the_current_name_when_the_new_name_is_not_a_valid_folder() {
        assert_eq!(
            update_folder_name_at_install("Old", "Old", Some("New: Part 2"), false, |_| false),
            "Old"
        );
    }

    #[test]
    fn update_never_renames_a_framework_folder() {
        assert_eq!(
            update_folder_name_at_install("Old", "Old", Some("New"), true, |_| false),
            "Old"
        );
    }

    #[test]
    fn update_without_a_new_name_keeps_the_current_name() {
        assert_eq!(
            update_folder_name_at_install("Old", "Old", None, false, |_| false),
            "Old"
        );
    }

    #[test]
    fn update_folder_names_change_only_the_updated_mod() {
        let renaming = UpdateFolderAtInstall {
            queued: "Old".to_string(),
            current: "Old".to_string(),
            install: "New".to_string(),
        };
        assert_eq!(
            renaming.names_for_lookup(&names(&["Old", "Other"])),
            names(&["Old", "Other"])
        );
        assert_eq!(
            renaming.names_for_install(&names(&["Old", "Other"])),
            names(&["New", "Other"])
        );
        assert_eq!(
            renaming.rename(),
            Some(importing::UpdateFolderRename {
                from: "Old".to_string(),
                to: "New".to_string(),
            })
        );

        let renamed_by_hand = UpdateFolderAtInstall {
            queued: "Old".to_string(),
            current: "Mine".to_string(),
            install: "Mine".to_string(),
        };
        assert_eq!(
            renamed_by_hand.names_for_lookup(&names(&["Old", "Other"])),
            names(&["Mine", "Other"])
        );
        assert_eq!(
            renamed_by_hand.names_for_install(&names(&["Old", "Other"])),
            names(&["Mine", "Other"])
        );
        assert_eq!(renamed_by_hand.rename(), None);
    }
}
