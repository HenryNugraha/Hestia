fn overlay_translated_profile(
    authoritative: &gamebanana::ProfileResponse,
    translated: &gamebanana::ProfileResponse,
) -> Option<gamebanana::ProfileResponse> {
    if authoritative.id == 0 || translated.id != authoritative.id {
        return None;
    }

    let mut merged = authoritative.clone();
    if !translated.name.trim().is_empty() {
        merged.name = translated.name.clone();
    }
    if translated.short_description.is_some() {
        merged.short_description = translated.short_description.clone();
    }
    if translated.html_text.is_some() {
        merged.html_text = translated.html_text.clone();
    }

    let translated_files = translated
        .files
        .iter()
        .chain(translated.archived_files.iter());
    for file in merged
        .files
        .iter_mut()
        .chain(merged.archived_files.iter_mut())
    {
        if file.id == 0 {
            continue;
        }
        let Some(translated_file) = translated_files.clone().find(|candidate| candidate.id == file.id)
        else {
            continue;
        };
        if !translated_file.file_name.trim().is_empty() {
            file.file_name = translated_file.file_name.clone();
        }
        if translated_file
            .description
            .as_deref()
            .is_some_and(|description| !description.trim().is_empty())
        {
            file.description = translated_file.description.clone();
        }
    }
    Some(merged)
}

impl HestiaApp {
    fn restart_active_translations_for_proxy_change(&mut self) {
        let gamebanana: Vec<(u64, String)> = self
            .translation_inflight
            .keys()
            .map(|(mod_id, lang, _)| (*mod_id, lang.clone()))
            .collect();
        let unlinked: HashSet<String> = self
            .unlinked_translation_inflight
            .keys()
            .map(|(mod_entry_id, _, _)| mod_entry_id.clone())
            .collect();

        self.cancelled_translation_requests
            .extend(self.translation_inflight.values().copied());
        self.cancelled_translation_requests
            .extend(self.unlinked_translation_inflight.values().copied());
        for cancellation in self.unlinked_translation_cancellations.values() {
            cancellation.store(true, Ordering::Relaxed);
        }
        self.translation_inflight.clear();
        self.unlinked_translation_inflight.clear();
        self.unlinked_translation_cancellations.clear();

        for (mod_id, lang) in gamebanana {
            self.request_translation_for_gamebanana_mod(mod_id, &lang, true);
        }
        for mod_entry_id in unlinked {
            if self
                .my_mods_translation_state
                .get(&mod_entry_id)
                .is_some_and(|state| state.unlinked_translation_enabled)
            {
                self.enable_unlinked_translation(&mod_entry_id, true);
            }
        }
    }

    fn current_translation_lang(&self) -> &'static str {
        match self.state.static_prefs.language {
            AppLanguage::English => "en",
            AppLanguage::Indonesian => "id",
            AppLanguage::ChineseSimplified => "cn",
            AppLanguage::Russian => "ru",
        }
    }

    fn translation_source_hash_from_raw(raw: &str) -> String {
        format!("{:016x}", xxh3_64(raw.as_bytes()))
    }

    fn translation_source_hash_from_profile(profile: &gamebanana::ProfileResponse) -> String {
        serde_json::to_vec(profile)
            .map(|raw| format!("{:016x}", xxh3_64(&raw)))
            .unwrap_or_else(|_| format!("{:016x}", xxh3_64(profile.name.as_bytes())))
    }

    fn unlinked_text_content_hash(content: &str) -> String {
        Sha256::digest(content.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn unlinked_translation_memory_key(lang: &str, content_hash: &str) -> String {
        format!("{lang}:{content_hash}")
    }

    fn next_translation_request_id(&mut self) -> u64 {
        self.translation_request_nonce = self.translation_request_nonce.wrapping_add(1);
        if self.translation_request_nonce == 0 {
            self.translation_request_nonce = 1;
        }
        self.translation_request_nonce
    }

    fn unlinked_texts_to_translate(&self, mod_entry_id: &str) -> Vec<(String, String)> {
        let Some(mod_entry) = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_entry_id)
        else {
            return Vec::new();
        };
        if mod_entry
            .source
            .as_ref()
            .and_then(|source| source.gamebanana.as_ref())
            .is_some()
        {
            return Vec::new();
        }
        Self::mod_texts_to_translate(mod_entry)
    }

    fn mod_text_files_to_translate(mod_entry: &ModEntry) -> Vec<String> {
        let personal_note_path = xxmi::personal_note_relative_path();
        mod_entry
            .metadata
            .extracted
            .text_sources
            .iter()
            .filter(|source| source.path != personal_note_path)
            .map(|source| source.content.trim())
            .filter(|content| !content.is_empty())
            .map(ToString::to_string)
            .collect()
    }

    fn mod_texts_to_translate(mod_entry: &ModEntry) -> Vec<(String, String)> {
        let mut contents = Vec::new();
        if let Some(description) = mod_entry
            .metadata
            .user
            .description
            .as_deref()
            .map(str::trim)
            .filter(|description| !description.is_empty())
        {
            contents.push(description.to_string());
        }
        contents.extend(Self::mod_text_files_to_translate(mod_entry));
        let mut seen = HashSet::new();
        contents
            .into_iter()
            .map(|content| {
                let content_hash = Self::unlinked_text_content_hash(&content);
                (content, content_hash)
            })
            .filter(|(_, content_hash)| seen.insert(content_hash.clone()))
            .collect()
    }

    fn unlinked_metadata_source_content(&self, mod_entry_id: &str) -> Option<String> {
        let mod_entry = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_entry_id)?;
        let source_path = mod_entry.metadata.extracted.readme_path.as_deref()?;
        if source_path == xxmi::personal_note_relative_path() {
            return None;
        }
        mod_entry
            .metadata
            .extracted
            .text_sources
            .iter()
            .find(|source| source.path == source_path)
            .map(|source| source.content.trim())
            .filter(|content| !content.is_empty())
            .map(ToString::to_string)
    }

    fn unlinked_translation_for_content(&self, mod_entry_id: &str, content: &str) -> Option<&str> {
        let content_hash = Self::unlinked_text_content_hash(content.trim());
        let key =
            Self::unlinked_translation_memory_key(self.current_translation_lang(), &content_hash);
        self.my_mods_translation_state
            .get(mod_entry_id)?
            .unlinked_translation_enabled
            .then(|| {
                self.my_mods_translation_state
                    .get(mod_entry_id)
                    .and_then(|state| state.unlinked_translations.get(&key))
                    .map(String::as_str)
            })
            .flatten()
    }

    fn unlinked_translation_cached(&self, mod_entry_id: &str, content: &str) -> Option<&str> {
        let content_hash = Self::unlinked_text_content_hash(content.trim());
        let key =
            Self::unlinked_translation_memory_key(self.current_translation_lang(), &content_hash);
        self.my_mods_translation_state
            .get(mod_entry_id)?
            .unlinked_translations
            .get(&key)
            .map(String::as_str)
    }

    const BATCH_TRANSLATION_DELIM: &str = "\n∎∎∎\n";

    fn translation_batches(strings: &[String]) -> Vec<&[String]> {
        const CHAR_LIMIT: usize = 11_000;
        let delim_len = Self::BATCH_TRANSLATION_DELIM.chars().count();
        let mut batches = Vec::new();

        let mut start = 0;
        while start < strings.len() {
            let mut end = start;
            let mut len = 0usize;
            while end < strings.len() {
                let add =
                    strings[end].chars().count() + if end == start { 0 } else { delim_len };
                if end > start && len + add > CHAR_LIMIT {
                    break;
                }
                len += add;
                end += 1;
            }
            if end == start {
                end = start + 1;
            }
            batches.push(&strings[start..end]);
            start = end;
        }
        batches
    }

    fn batch_translation_hashes(strings: &[String]) -> Vec<String> {
        Self::translation_batches(strings)
            .into_iter()
            .map(|chunk| {
                Self::unlinked_text_content_hash(&chunk.join(Self::BATCH_TRANSLATION_DELIM))
            })
            .collect()
    }

    fn read_batch_translation(
        &self,
        mod_entry_id: &str,
        chunk: &[String],
        blob: &str,
        result: &mut HashMap<String, String>,
    ) {
        const SPLIT: &str = "∎∎∎";
        let Some(translated) = self.unlinked_translation_cached(mod_entry_id, blob) else {
            return;
        };
        let parts: Vec<&str> = translated.split(SPLIT).map(str::trim).collect();
        if parts.len() == chunk.len() {
            for (original, part) in chunk.iter().zip(parts) {
                if !part.is_empty() {
                    result.insert(original.clone(), part.to_string());
                }
            }
        }
    }

    pub(crate) fn batch_translate_strings(
        &mut self,
        mod_entry_id: &str,
        strings: &[String],
    ) -> HashMap<String, String> {
        let mut result = HashMap::new();
        for chunk in Self::translation_batches(strings) {
            let blob = chunk.join(Self::BATCH_TRANSLATION_DELIM);
            self.request_unlinked_text_translation(mod_entry_id, blob.clone(), false);
            self.read_batch_translation(mod_entry_id, chunk, &blob, &mut result);
        }
        result
    }

    fn cached_batch_translations(
        &self,
        mod_entry_id: &str,
        strings: &[String],
    ) -> HashMap<String, String> {
        let mut result = HashMap::new();
        for chunk in Self::translation_batches(strings) {
            let blob = chunk.join(Self::BATCH_TRANSLATION_DELIM);
            self.read_batch_translation(mod_entry_id, chunk, &blob, &mut result);
        }
        result
    }

    fn request_unlinked_text_translation(
        &mut self,
        mod_entry_id: &str,
        content: String,
        force_refresh: bool,
    ) {
        let lang = self.current_translation_lang().to_string();
        let content_hash = Self::unlinked_text_content_hash(&content);
        let memory_key = Self::unlinked_translation_memory_key(&lang, &content_hash);
        if !force_refresh {
            if let Some(translation) = cached_unlinked_text_translation(&lang, &content_hash) {
                self.my_mods_translation_state
                    .entry(mod_entry_id.to_string())
                    .or_default()
                    .unlinked_translations
                    .insert(memory_key, translation);
                return;
            }
        }

        let inflight_key = (mod_entry_id.to_string(), lang.clone(), content_hash.clone());
        if self
            .unlinked_translation_inflight
            .contains_key(&inflight_key)
        {
            return;
        }
        let request_id = self.next_translation_request_id();
        self.unlinked_translation_inflight
            .insert(inflight_key, request_id);
        let cancellation = Arc::new(AtomicBool::new(false));
        self.unlinked_translation_cancellations
            .insert(request_id, Arc::clone(&cancellation));
        self.my_mods_translation_state
            .entry(mod_entry_id.to_string())
            .or_default()
            .unlinked_loading
            .insert(memory_key);
        let _ = self
            .translation_request_tx
            .send(TranslationRequest::UnlinkedText {
                request_id,
                cancellation,
                mod_entry_id: mod_entry_id.to_string(),
                lang,
                content,
                content_hash,
                force_refresh,
            });
    }

    fn enable_unlinked_translation(&mut self, mod_entry_id: &str, force_refresh: bool) {
        self.my_mods_translation_state
            .entry(mod_entry_id.to_string())
            .or_default()
            .unlinked_translation_enabled = true;
        for (content, _) in self.unlinked_texts_to_translate(mod_entry_id) {
            self.request_unlinked_text_translation(mod_entry_id, content, force_refresh);
        }
    }

    fn disable_unlinked_translation(&mut self, mod_entry_id: &str) {
        if let Some(state) = self.my_mods_translation_state.get_mut(mod_entry_id) {
            state.unlinked_translation_enabled = false;
            state.unlinked_loading.clear();
        }
    }

    fn cancel_unlinked_translation(&mut self, mod_entry_id: &str) {
        let keys: Vec<(String, String, String)> = self
            .unlinked_translation_inflight
            .keys()
            .filter(|(inflight_mod_id, _, _)| inflight_mod_id == mod_entry_id)
            .cloned()
            .collect();
        for key in keys {
            if let Some(request_id) = self.unlinked_translation_inflight.remove(&key) {
                if let Some(cancellation) = self.unlinked_translation_cancellations.get(&request_id)
                {
                    cancellation.store(true, Ordering::Relaxed);
                }
                self.cancelled_translation_requests.insert(request_id);
            }
        }
        self.disable_unlinked_translation(mod_entry_id);
    }

    fn cancel_gamebanana_translation(&mut self, mod_id: u64) {
        let keys: Vec<(u64, String, String)> = self
            .translation_inflight
            .keys()
            .filter(|(inflight_mod_id, _, _)| *inflight_mod_id == mod_id)
            .cloned()
            .collect();
        for key in keys {
            if let Some(request_id) = self.translation_inflight.remove(&key) {
                self.cancelled_translation_requests.insert(request_id);
            }
        }
        self.set_translation_loading_for_gamebanana_mod(mod_id, false);
    }

    pub(crate) fn handle_unlinked_metadata_source_changed(&mut self, mod_entry_id: &str) {
        if !self.state.static_prefs.always_translate_mod_details {
            self.disable_unlinked_translation(mod_entry_id);
            return;
        }
        self.my_mods_translation_state
            .entry(mod_entry_id.to_string())
            .or_default()
            .unlinked_translation_enabled = true;
        if let Some(content) = self.unlinked_metadata_source_content(mod_entry_id) {
            self.request_unlinked_text_translation(mod_entry_id, content, false);
        }
    }

    fn translation_cache_key(mod_id: u64, lang: &str, source_hash: &str) -> String {
        format!("gb_profile_{mod_id}-{lang}-{source_hash}.json")
    }

    fn legacy_translation_cache_key(mod_id: u64, lang: &str) -> String {
        format!("gb_profile_{mod_id}-{lang}.json")
    }

    fn translation_cache_path(mod_id: u64, lang: &str, source_hash: &str) -> std::path::PathBuf {
        persistence::cache_file_path(&Self::translation_cache_key(mod_id, lang, source_hash))
    }

    fn cached_translation_profile(
        mod_id: u64,
        lang: &str,
        source_hash: &str,
    ) -> Option<gamebanana::ProfileResponse> {
        let cache_path = Self::translation_cache_path(mod_id, lang, source_hash);
        std::fs::read_to_string(cache_path)
            .ok()
            .and_then(|json| serde_json::from_str::<gamebanana::ProfileResponse>(&json).ok())
    }

    fn translation_cache_index_path() -> std::path::PathBuf {
        persistence::runtime_temp_cache_dir().join("translation-cache-index.json")
    }

    fn known_translation_source_hash_for_gamebanana_mod(&self, mod_id: u64) -> String {
        if let Some(detail) = self.browse_state.details.get(&mod_id) {
            return Self::translation_source_hash_from_profile(&detail.profile);
        }

        self.state
            .mods
            .iter()
            .filter_map(|mod_entry| {
                let source = mod_entry.source.as_ref()?;
                let link = source.gamebanana.as_ref()?;
                (link.mod_id == mod_id).then_some(source)
            })
            .find_map(|source| {
                source
                    .raw_profile_json
                    .as_deref()
                    .map(Self::translation_source_hash_from_raw)
                    .or_else(|| {
                        source
                            .snapshot
                            .as_ref()
                            .and_then(|snapshot| serde_json::to_vec(snapshot).ok())
                            .map(|raw| format!("{:016x}", xxh3_64(&raw)))
                    })
            })
            .unwrap_or_else(|| "unknown".to_string())
    }

    fn current_profile_for_gamebanana_mod(
        &self,
        mod_id: u64,
    ) -> Option<gamebanana::ProfileResponse> {
        if let Some(detail) = self.browse_state.details.get(&mod_id) {
            if detail.profile.id == mod_id && !detail.is_tool {
                return Some(detail.profile.clone());
            }
        }

        self.state.mods.iter().find_map(|mod_entry| {
            let source = mod_entry.source.as_ref()?;
            let link = source.gamebanana.as_ref()?;
            if link.mod_id != mod_id || gamebanana::is_tool_url(&link.url) {
                return None;
            }
            source_profile_for_compare(source).filter(|profile| profile.id == mod_id)
        })
    }

    fn apply_translated_profile(
        &mut self,
        mod_id: u64,
        lang: &str,
        source_hash: &str,
        profile: gamebanana::ProfileResponse,
    ) {
        let Some(authoritative) = self.current_profile_for_gamebanana_mod(mod_id) else {
            self.set_translation_loading_for_gamebanana_mod(mod_id, false);
            return;
        };
        let Some(profile) = overlay_translated_profile(&authoritative, &profile) else {
            self.set_translation_loading_for_gamebanana_mod(mod_id, false);
            self.log_warn(format!(
                "ignored translated GameBanana profile {mod_id}: profile identity did not match"
            ));
            return;
        };

        if let Some(detail) = self
            .browse_state
            .details
            .get_mut(&mod_id)
            .filter(|detail| !detail.is_tool)
        {
            let detail = Arc::make_mut(detail);
            let markdown = prepare_markdown_for_display(
                profile.html_text.as_deref().unwrap_or_default(),
                None,
                Some(mod_id),
                &self.portable,
            );

            detail.translated_profile = Some(profile.clone());
            detail.translation_lang = Some(lang.to_string());
            detail.translation_loading = false;
            detail.markdown = markdown;
        }

        let mod_ids_to_update: Vec<String> = self
            .state
            .mods
            .iter()
            .filter(|m| {
                m.source
                    .as_ref()
                    .and_then(|s| s.gamebanana.as_ref())
                    .is_some_and(|l| {
                        l.mod_id == mod_id && !gamebanana::is_tool_url(&l.url)
                    })
            })
            .map(|m| m.id.clone())
            .collect();

        for mod_entry_id in mod_ids_to_update {
            let state = self
                .my_mods_translation_state
                .entry(mod_entry_id)
                .or_default();
            state.translated_profile = Some(profile.clone());
            state.translation_lang = Some(lang.to_string());
            state.translation_source_hash = Some(source_hash.to_string());
            state.translation_loading = false;
        }
    }

    fn set_translation_loading_for_gamebanana_mod(&mut self, mod_id: u64, loading: bool) {
        if let Some(detail) = self.browse_state.details.get_mut(&mod_id) {
            if detail.translation_loading != loading {
                Arc::make_mut(detail).translation_loading = loading;
            }
        }

        let mod_ids_to_update: Vec<String> = self
            .state
            .mods
            .iter()
            .filter(|m| {
                m.source
                    .as_ref()
                    .and_then(|s| s.gamebanana.as_ref())
                    .map(|l| l.mod_id == mod_id)
                    .unwrap_or(false)
            })
            .map(|m| m.id.clone())
            .collect();

        for mod_entry_id in mod_ids_to_update {
            let state = self
                .my_mods_translation_state
                .entry(mod_entry_id)
                .or_default();
            state.translation_loading = loading;
        }
    }

    fn request_translation_for_gamebanana_mod(
        &mut self,
        mod_id: u64,
        lang: &str,
        force_refresh: bool,
    ) {
        let source_hash = self.known_translation_source_hash_for_gamebanana_mod(mod_id);
        let inflight_key = (mod_id, lang.to_string(), source_hash.clone());
        if self.translation_inflight.contains_key(&inflight_key) {
            self.set_translation_loading_for_gamebanana_mod(mod_id, true);
            return;
        }

        if !force_refresh {
            if let Some(profile) = Self::cached_translation_profile(mod_id, lang, &source_hash) {
                self.apply_translated_profile(mod_id, lang, &source_hash, profile);
                return;
            }
        }

        self.set_translation_loading_for_gamebanana_mod(mod_id, true);
        let request_id = self.next_translation_request_id();
        self.translation_inflight.insert(inflight_key, request_id);
        let _ = self
            .translation_request_tx
            .send(TranslationRequest::GameBanana {
                request_id,
                mod_id,
                lang: lang.to_string(),
                source_hash,
                force_refresh,
            });
    }

    fn request_translation_for_mod_entry(&mut self, mod_entry_id: &str, force_refresh: bool) {
        let Some(gb_id) = self
            .state
            .mods
            .iter()
            .find(|m| m.id == mod_entry_id)
            .and_then(|m| m.source.as_ref())
            .and_then(|s| s.gamebanana.as_ref())
            .map(|l| l.mod_id)
        else {
            return;
        };
        let lang = self.current_translation_lang();
        self.request_translation_for_gamebanana_mod(gb_id, lang, force_refresh);
    }

    pub(crate) fn maybe_translate_gamebanana_mod_details(&mut self, mod_id: u64) {
        if !self.state.static_prefs.always_translate_mod_details {
            return;
        }
        if mod_id == 0 {
            return;
        }
        let lang = self.current_translation_lang();
        self.request_translation_for_gamebanana_mod(mod_id, lang, false);
    }

    pub(crate) fn maybe_translate_my_mod_details(&mut self, mod_entry_id: &str) {
        if !self.state.static_prefs.always_translate_mod_details {
            return;
        }
        let linked = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_entry_id)
            .is_some_and(|mod_entry| {
                mod_entry
                    .source
                    .as_ref()
                    .and_then(|source| source.gamebanana.as_ref())
                    .is_some()
            });
        if linked {
            self.request_translation_for_mod_entry(mod_entry_id, false);
        } else {
            self.enable_unlinked_translation(mod_entry_id, false);
        }
    }

    pub(crate) fn translate_game_overlay_info(&mut self, mod_entry_id: &str) {
        if !self.state.static_prefs.always_translate_mod_details {
            return;
        }
        self.maybe_translate_my_mod_details(mod_entry_id);
        let Some(mod_entry) = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_entry_id)
        else {
            return;
        };
        if mod_entry
            .source
            .as_ref()
            .and_then(|source| source.gamebanana.as_ref())
            .is_none()
        {
            return;
        }
        let files = Self::mod_text_files_to_translate(mod_entry);
        if files.is_empty() {
            return;
        }
        self.my_mods_translation_state
            .entry(mod_entry_id.to_string())
            .or_default()
            .unlinked_translation_enabled = true;
        for content in files {
            self.request_unlinked_text_translation(mod_entry_id, content, false);
        }
    }

    pub(crate) fn toggle_browse_translation(&mut self, mod_id: u64) {
        let Some(detail) = self.browse_state.details.get(&mod_id) else {
            return;
        };

        if detail.translation_loading {
            self.cancel_gamebanana_translation(mod_id);
            return;
        }

        if detail.translation_lang.is_some() {
            let markdown = prepare_markdown_for_display(
                detail.profile.html_text.as_deref().unwrap_or_default(),
                None,
                Some(mod_id),
                &self.portable,
            );

            if let Some(detail) = self.browse_state.details.get_mut(&mod_id) {
                let detail = Arc::make_mut(detail);
                detail.translation_lang = None;
                detail.translated_profile = None;
                detail.markdown = markdown;
            }
            return;
        }

        let lang = self.current_translation_lang();
        self.request_translation_for_gamebanana_mod(mod_id, lang, false);
    }

    pub(crate) fn retranslate_browse_translation(&mut self, mod_id: u64) {
        let lang = self.current_translation_lang();
        self.request_translation_for_gamebanana_mod(mod_id, lang, true);
    }

    pub(crate) fn toggle_my_mods_translation(&mut self, mod_id: String) {
        let linked = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_id)
            .is_some_and(|mod_entry| {
                mod_entry
                    .source
                    .as_ref()
                    .and_then(|source| source.gamebanana.as_ref())
                    .is_some()
            });
        if !linked {
            let active = self
                .my_mods_translation_state
                .get(&mod_id)
                .is_some_and(|state| state.unlinked_translation_enabled);
            if active {
                self.cancel_unlinked_translation(&mod_id);
            } else {
                self.enable_unlinked_translation(&mod_id, false);
            }
            return;
        }

        let translation_loading = self
            .my_mods_translation_state
            .entry(mod_id.clone())
            .or_default()
            .translation_loading;

        if translation_loading {
            let gamebanana_id = self
                .state
                .mods
                .iter()
                .find(|mod_entry| mod_entry.id == mod_id)
                .and_then(|mod_entry| mod_entry.source.as_ref())
                .and_then(|source| source.gamebanana.as_ref())
                .map(|link| link.mod_id);
            if let Some(gamebanana_id) = gamebanana_id {
                self.cancel_gamebanana_translation(gamebanana_id);
            }
            return;
        }

        let translation_state = self
            .my_mods_translation_state
            .entry(mod_id.clone())
            .or_default();

        if translation_state.translation_lang.is_some() {
            translation_state.translation_lang = None;
            translation_state.translated_profile = None;
            translation_state.unlinked_translation_enabled = false;
            return;
        }

        self.request_translation_for_mod_entry(&mod_id, false);
    }

    pub(crate) fn retranslate_my_mods_translation(&mut self, mod_id: String) {
        let linked = self
            .state
            .mods
            .iter()
            .find(|mod_entry| mod_entry.id == mod_id)
            .is_some_and(|mod_entry| {
                mod_entry
                    .source
                    .as_ref()
                    .and_then(|source| source.gamebanana.as_ref())
                    .is_some()
            });
        if linked {
            self.request_translation_for_mod_entry(&mod_id, true);
        } else {
            self.enable_unlinked_translation(&mod_id, true);
        }
    }

    pub(crate) fn retranslate_visible_detail_after_language_change(&mut self) {
        if !self.state.static_prefs.always_translate_mod_details {
            return;
        }

        match self.current_view {
            ViewMode::Browse => {
                let Some(mod_id) = self.browse_state.selected_mod_id else {
                    return;
                };
                if !self.browse_detail_open {
                    return;
                }

                let translation_active = self
                    .browse_state
                    .details
                    .get(&mod_id)
                    .map(|detail| detail.translation_lang.is_some())
                    .unwrap_or(false);
                if !translation_active {
                    return;
                }

                let lang = self.current_translation_lang();
                self.request_translation_for_gamebanana_mod(mod_id, lang, false);
            }
            ViewMode::Library => {
                if !self.mod_detail_open {
                    return;
                }

                let Some(mod_entry_id) = self.selected_mod().map(|mod_entry| mod_entry.id.clone())
                else {
                    return;
                };

                let translation_active = self
                    .my_mods_translation_state
                    .get(&mod_entry_id)
                    .is_some_and(|state| {
                        state.translation_lang.is_some() || state.unlinked_translation_enabled
                    });
                if !translation_active {
                    return;
                }

                self.maybe_translate_my_mod_details(&mod_entry_id);
            }
        }
    }

    pub(crate) fn handle_translation_events(&mut self) {
        while let Ok(event) = self.translation_event_rx.try_recv() {
            let TranslationEvent::GameBanana {
                request_id,
                mod_id,
                lang,
                source_hash,
                result,
            } = event
            else {
                let TranslationEvent::UnlinkedText {
                    request_id,
                    mod_entry_id,
                    lang,
                    content_hash,
                    result,
                } = event
                else {
                    unreachable!();
                };
                let inflight_key = (mod_entry_id.clone(), lang.clone(), content_hash.clone());
                if self.unlinked_translation_inflight.get(&inflight_key) == Some(&request_id) {
                    self.unlinked_translation_inflight.remove(&inflight_key);
                }
                self.unlinked_translation_cancellations.remove(&request_id);
                if self.cancelled_translation_requests.remove(&request_id) {
                    continue;
                }
                let memory_key = Self::unlinked_translation_memory_key(&lang, &content_hash);
                if let Some(state) = self.my_mods_translation_state.get_mut(&mod_entry_id) {
                    if !self
                        .unlinked_translation_inflight
                        .contains_key(&inflight_key)
                    {
                        state.unlinked_loading.remove(&memory_key);
                    }
                }
                let expected = self
                    .state
                    .mods
                    .iter()
                    .find(|mod_entry| mod_entry.id == mod_entry_id)
                    .is_some_and(|mod_entry| {
                        Self::mod_texts_to_translate(mod_entry)
                            .iter()
                            .any(|(_, hash)| hash == &content_hash)
                    })
                    || self
                        .game_overlay_hotkey_label_hashes(&mod_entry_id)
                        .contains(&content_hash);
                if lang != self.current_translation_lang() || !expected {
                    continue;
                }
                match result {
                    Ok(translation) => {
                        self.my_mods_translation_state
                            .entry(mod_entry_id.clone())
                            .or_default()
                            .unlinked_translations
                            .insert(memory_key, translation);
                        self.resend_game_overlay_info(|mod_entry| mod_entry.id == mod_entry_id);
                        self.resend_game_overlay_hotkeys(&mod_entry_id);
                    }
                    Err(err) => {
                        let text = self.text();
                        self.set_message_ok(text.translation_failed());
                        self.log_error(&format!("Translation failed for unlinked mod: {err}"));
                    }
                }
                continue;
            };
            let inflight_key = (mod_id, lang.clone(), source_hash.clone());
            if self.translation_inflight.get(&inflight_key) == Some(&request_id) {
                self.translation_inflight.remove(&inflight_key);
            }
            if self.cancelled_translation_requests.remove(&request_id) {
                continue;
            }

            if lang != self.current_translation_lang() {
                let still_loading = self
                    .translation_inflight
                    .iter()
                    .any(|((inflight_mod_id, _, _), _)| *inflight_mod_id == mod_id);
                self.set_translation_loading_for_gamebanana_mod(mod_id, still_loading);
                continue;
            }

            let current_source_hash = self.known_translation_source_hash_for_gamebanana_mod(mod_id);
            if source_hash != current_source_hash {
                let still_loading = self
                    .translation_inflight
                    .iter()
                    .any(|((inflight_mod_id, _, _), _)| *inflight_mod_id == mod_id);
                self.set_translation_loading_for_gamebanana_mod(mod_id, still_loading);
                continue;
            }

            match result {
                Ok(profile) => {
                    self.apply_translated_profile(mod_id, &lang, &source_hash, profile);
                    self.resend_game_overlay_info(|mod_entry| {
                        mod_entry
                            .source
                            .as_ref()
                            .and_then(|source| source.gamebanana.as_ref())
                            .is_some_and(|link| link.mod_id == mod_id)
                    });
                }
                Err(err) => {
                    self.set_translation_loading_for_gamebanana_mod(mod_id, false);

                    let text = self.text();
                    self.set_message_ok(text.translation_failed());
                    self.log_error(&format!("Translation failed for mod {mod_id}: {err}"));
                }
            }
        }
    }

    fn known_translation_mod_ids(&self) -> HashSet<u64> {
        let mut mod_ids: HashSet<u64> = self.browse_state.details.keys().copied().collect();
        mod_ids.extend(self.state.mods.iter().filter_map(|mod_entry| {
            mod_entry
                .source
                .as_ref()
                .and_then(|source| source.gamebanana.as_ref())
                .map(|link| link.mod_id)
        }));
        mod_ids
    }

    pub(crate) fn clear_translation_caches(&mut self) {
        for detail in self.browse_state.details.values_mut() {
            let detail = Arc::make_mut(detail);
            detail.translated_profile = None;
            detail.translation_lang = None;
            detail.translation_loading = false;
        }
        self.my_mods_translation_state.clear();
        self.cancelled_translation_requests
            .extend(self.translation_inflight.values().copied());
        self.cancelled_translation_requests
            .extend(self.unlinked_translation_inflight.values().copied());
        self.translation_inflight.clear();
        self.unlinked_translation_inflight.clear();
        for cancellation in self.unlinked_translation_cancellations.values() {
            cancellation.store(true, Ordering::Relaxed);
        }
        self.unlinked_translation_cancellations.clear();

        let index_path = Self::translation_cache_index_path();
        if let Ok(raw) = std::fs::read_to_string(&index_path) {
            if let Ok(cache_keys) = serde_json::from_str::<Vec<String>>(&raw) {
                for cache_key in cache_keys {
                    let _ = std::fs::remove_file(persistence::cache_file_path(&cache_key));
                }
            }
            let _ = std::fs::remove_file(&index_path);
        }

        let langs = ["en", "id", "cn", "ru"];
        for mod_id in self.known_translation_mod_ids() {
            for lang in langs {
                let _ = std::fs::remove_file(persistence::cache_file_path(
                    &Self::legacy_translation_cache_key(mod_id, lang),
                ));
                let source_hash = self.known_translation_source_hash_for_gamebanana_mod(mod_id);
                let _ = std::fs::remove_file(persistence::cache_file_path(
                    &Self::translation_cache_key(mod_id, lang, &source_hash),
                ));
            }
        }
    }
}

#[cfg(test)]
mod translation_tests {
    use super::*;

    fn file(id: u64, name: &str, url: &str) -> gamebanana::ModFile {
        gamebanana::ModFile {
            id,
            file_name: name.to_string(),
            file_size: 10,
            date_added: id as i64,
            download_count: id,
            description: None,
            version: None,
            download_url: Some(url.to_string()),
            is_archived: false,
            md5: None,
        }
    }

    #[test]
    fn translated_profile_overlays_text_without_replacing_current_catalog() {
        let mut current_old = file(
            1852109,
            "si_sorceress.7z",
            "https://gamebanana.com/dl/1852109",
        );
        current_old.description = Some("Old current label".to_string());
        let mut current_v2 = file(
            1858161,
            "si_sorceressv2.7z",
            "https://gamebanana.com/dl/1858161",
        );
        current_v2.description = Some("V2 current label".to_string());
        let mut current_archived = file(
            1850000,
            "si_sorceress_old.7z",
            "https://gamebanana.com/dl/1850000",
        );
        current_archived.is_archived = true;
        current_archived.description = Some("Archive current label".to_string());
        let current = gamebanana::ProfileResponse {
            id: 728699,
            name: "Si Sorceress".to_string(),
            html_text: Some("current description".to_string()),
            download_count: 1371,
            is_withheld: true,
            files: vec![current_old.clone(), current_v2.clone()],
            archived_files: vec![current_archived.clone()],
            ..Default::default()
        };
        let mut translated_v2 = current_v2.clone();
        translated_v2.file_name = "si_sorceress_v2_traduit.7z".to_string();
        translated_v2.description = Some("V2 translated label".to_string());
        let mut translated_old = current_old.clone();
        translated_old.file_name = "si_sorceress_traduit.7z".to_string();
        translated_old.description = Some("Old translated label".to_string());
        let translated = gamebanana::ProfileResponse {
            id: 728699,
            name: "Si Sorceress (translated)".to_string(),
            html_text: Some("translated description".to_string()),
            download_count: 1,
            is_withheld: false,
            files: vec![translated_v2],
            archived_files: vec![translated_old],
            ..Default::default()
        };

        let merged = overlay_translated_profile(&current, &translated).unwrap();

        assert_eq!(merged.name, "Si Sorceress (translated)");
        assert_eq!(merged.html_text.as_deref(), Some("translated description"));
        assert_eq!(
            merged.files.iter().map(|file| file.id).collect::<Vec<_>>(),
            vec![1852109, 1858161]
        );
        assert_eq!(
            merged.files[1].download_url.as_deref(),
            Some("https://gamebanana.com/dl/1858161")
        );
        assert_eq!(merged.files[0].file_name, "si_sorceress_traduit.7z");
        assert_eq!(
            merged.files[0].description.as_deref(),
            Some("Old translated label")
        );
        assert_eq!(merged.files[1].file_name, "si_sorceress_v2_traduit.7z");
        assert_eq!(
            merged.files[1].description.as_deref(),
            Some("V2 translated label")
        );
        assert_eq!(merged.archived_files.len(), 1);
        assert_eq!(merged.archived_files[0].id, 1850000);
        assert_eq!(merged.archived_files[0].file_name, current_archived.file_name);
        assert_eq!(
            merged.archived_files[0].description.as_deref(),
            Some("Archive current label")
        );
        assert_eq!(merged.download_count, 1371);
        assert!(merged.is_withheld);

        let mut translated_without_v2 = translated.clone();
        translated_without_v2.files.clear();
        let merged_without_v2 = overlay_translated_profile(&current, &translated_without_v2).unwrap();
        assert_eq!(merged_without_v2.files[1].file_name, current_v2.file_name);
        assert_eq!(
            merged_without_v2.files[1].description.as_deref(),
            Some("V2 current label")
        );
    }

    #[test]
    fn translated_profile_with_wrong_identity_is_rejected() {
        let current = gamebanana::ProfileResponse {
            id: 728699,
            ..Default::default()
        };
        let translated = gamebanana::ProfileResponse {
            id: 728107,
            ..Default::default()
        };

        assert!(overlay_translated_profile(&current, &translated).is_none());
    }
}
