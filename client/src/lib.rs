//! # teahouse-client
//!
//! The client engine of docs/zh/b-commands.md: every teahouse is a full local
//! clone, and the interface reaches it only through the commands of §4,
//! never through git. Git is libgit2 inside the process; no git program is
//! ever run, so the same engine builds for Android.
//!
//! Layout of the engine's root directory:
//!
//! ```text
//! <root>/houses/<house-id>/   the teahouse's git repository (bare)
//! <root>/blobs/<sha256>       local copies of attachments (§1.6)
//! <root>/device, device.pub   this device's key (made on first use)
//! <root>/known_hosts          relay host keys, pinned on first use
//! <root>/drafts/<house>/      what people wrote when the relay refused it
//! ```

pub mod commit;
pub mod error;
pub mod export;
pub mod format;
pub mod git;
pub mod house;
pub mod identity;
pub mod mcp;
pub mod model;
pub mod remote;
#[cfg(not(target_os = "android"))]
pub mod seed;
pub mod serve;
pub mod sync;
pub mod transport;
pub mod write;

use error::{Code, Error, Result};
use house::Snapshot;
use identity::Identity;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use teahouse_core::PublicKey;
use write::{ChangeArg, Content, SectionArg, WorkKindArg, Writer};

/// `invite`'s options (docs/zh/b-commands.md; `kind`/`agent`: docs/zh/16-machines.md).
#[derive(Debug, Default, Deserialize)]
pub struct InviteOptions {
    pub role: Option<String>,
    pub name: Option<String>,
    pub days: Option<u64>,
    /// `"machine"` for a machine's seat (an AI, a CI job; any role). The
    /// older `"ai"` is still accepted.
    pub kind: Option<String>,
    pub agent: Option<String>,
}

pub struct Client {
    root: PathBuf,
}

/// House ids name directories; keep them to what the relay allows.
fn valid_house_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && !id.starts_with(['.', '-'])
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

/// A git repository: a clone with a work tree, or a bare one.
fn is_repository(dir: &Path) -> bool {
    dir.join(".git").exists() || dir.join("HEAD").is_file()
}

/// The code and the relay of a pasted invitation (`TH-…@<relay>`); `relay`,
/// when given, goes first.
fn invitation<'a>(relay: Option<&'a str>, code: &'a str) -> Result<(&'a str, remote::Endpoint)> {
    let (code_part, from_code) = match code.trim().split_once('@') {
        Some((c, r)) => (c.trim(), Some(r.trim())),
        None => (code.trim(), None),
    };
    let relay = relay
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .or(from_code)
        .ok_or_else(|| {
            Error::invalid("which relay? the invitation has no address / 邀请里没有 Relay 地址")
                .with("field", "relay")
        })?;
    Ok((code_part, remote::Endpoint::parse(relay)?))
}

impl Client {
    pub fn new(root: impl Into<PathBuf>) -> Client {
        Client { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn houses_dir(&self) -> PathBuf {
        self.root.join("houses")
    }

    pub(crate) fn known_hosts(&self) -> PathBuf {
        self.root.join("known_hosts")
    }

    fn device_key(&self) -> Option<PublicKey> {
        let line = std::fs::read_to_string(self.root.join("device.pub")).ok()?;
        PublicKey::parse(line.trim()).ok()
    }

    /// This device's key, made on first use.
    pub fn identity(&self) -> Result<Identity> {
        Identity::load_or_create(&self.root)
    }

    pub fn snapshot(&self, house: &str) -> Result<Snapshot> {
        let dir = self.houses_dir().join(house);
        if !valid_house_id(house) || !is_repository(&dir) {
            return Err(Error::not_found(format!(
                "no room {house:?} on this device / 本机没有这间包厢"
            ))
            .with("house", house));
        }
        Snapshot::load(
            house,
            &dir,
            &self.root.join("blobs"),
            self.device_key().as_ref(),
        )
    }

    /// Every teahouse cloned on this device, by id.
    pub fn house_ids(&self) -> Result<Vec<String>> {
        let mut ids: Vec<String> = match std::fs::read_dir(self.houses_dir()) {
            Ok(rd) => rd
                .filter_map(|e| e.ok())
                .filter(|e| is_repository(&e.path()))
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| valid_house_id(n))
                .collect(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        ids.sort();
        Ok(ids)
    }

    pub fn houses(&self) -> Result<Vec<model::HouseSummary>> {
        self.house_ids()?
            .iter()
            .map(|id| self.snapshot(id)?.summary())
            .collect()
    }

    /// What is new for this device's member (0026): one room's, or every
    /// room's, newest first.
    pub fn inbox(&self, house: Option<&str>) -> Result<Vec<model::Notification>> {
        let ids = match house {
            Some(h) => vec![h.to_string()],
            None => self.house_ids()?,
        };
        let mut all = Vec::new();
        for h in &ids {
            all.extend(self.snapshot(h)?.inbox()?);
        }
        all.sort_by(|a, b| b.when.cmp(&a.when));
        Ok(all)
    }

    /// Syncs one teahouse and returns where it stands. Being offline or
    /// refused is a state here, not an error.
    pub fn sync_house(&self, house: &str) -> Result<model::SyncState> {
        let snap = self.snapshot(house)?;
        let identity = self.identity()?;
        let link = sync::Link {
            repo: snap.git.repo(),
            identity: &identity,
            known_hosts: &self.known_hosts(),
            blobs: &self.root.join("blobs"),
        };
        if let Err(e) = link.sync() {
            if e.code == Code::Internal {
                return Err(e);
            }
            // Anything else is recorded and shows in the state.
        }
        self.snapshot(house)?.summary_sync()
    }

    /// The member's choice when the relay's history was changed (0020):
    /// accept it, or stay on the old version (read only) for now.
    pub fn choose_history(&self, house: &str, accept: bool) -> Result<model::SyncState> {
        let snap = self.snapshot(house)?;
        let identity = self.identity()?;
        let link = sync::Link {
            repo: snap.git.repo(),
            identity: &identity,
            known_hosts: &self.known_hosts(),
            blobs: &self.root.join("blobs"),
        };
        if accept {
            link.accept_history()?;
        } else {
            link.keep_history()?;
        }
        self.snapshot(house)?.summary_sync()
    }

    /// Clones a teahouse from a relay with this device's key.
    pub fn join(&self, relay: &str, house: &str) -> Result<model::HouseSummary> {
        if !valid_house_id(house) {
            return Err(
                Error::invalid(format!("not a teahouse id: {house:?}")).with("house", house)
            );
        }
        let dir = self.houses_dir().join(house);
        if dir.exists() {
            return Err(Error::invalid(format!(
                "room {house} is already on this device / 本机已经有这间包厢"
            ))
            .with("house", house));
        }
        let url = transport::house_url(relay, house)?;
        let identity = self.identity()?;
        std::fs::create_dir_all(self.houses_dir())?;
        let repo = git2::Repository::init_bare(&dir)?;
        repo.remote("origin", &url)?;
        let link = sync::Link {
            repo: &repo,
            identity: &identity,
            known_hosts: &self.known_hosts(),
            blobs: &self.root.join("blobs"),
        };
        if let Err(e) = link.sync() {
            drop(repo);
            let _ = std::fs::remove_dir_all(&dir);
            return Err(e);
        }
        self.snapshot(house)?.summary()
    }

    /// The relay a teahouse syncs with.
    fn endpoint(&self, snap: &Snapshot) -> Result<(remote::Endpoint, String)> {
        let remote = snap
            .git
            .repo()
            .find_remote("origin")
            .map_err(|_| Error::invalid("this room has no relay / 这间包厢没有 Relay"))?;
        let url = remote.url().unwrap_or_default().to_string();
        let house = sync::house_of_url(&url).unwrap_or_else(|| snap.id.clone());
        Ok((remote::Endpoint::of_house_url(&url)?, house))
    }

    /// The host creates an invitation; returns the whole invitation to pass
    /// on, `TH-XXXX-XXXX-XXXX-XXXX@<relay>`.
    pub fn invite(&self, house: &str, opts: &InviteOptions) -> Result<String> {
        let InviteOptions {
            role,
            name,
            days,
            kind,
            agent,
        } = opts;
        let (role, name, kind, agent) = (
            role.as_deref(),
            name.as_deref(),
            kind.as_deref(),
            agent.as_deref(),
        );
        let snap = self.snapshot(house)?;
        if snap.me.as_ref().map(|m| m.role) != Some(teahouse_core::Role::Host) {
            return Err(
                Error::new(Code::Forbidden, "only the host invites / 只有东家能邀请")
                    .with("action", "invite"),
            );
        }
        let (endpoint, remote_house) = self.endpoint(&snap)?;
        let mut cmd = format!("invite {remote_house}");
        if let Some(r) = role {
            cmd.push_str(&format!(" --role {}", remote::quote(r)));
        }
        if let Some(n) = name.filter(|n| !n.trim().is_empty()) {
            cmd.push_str(&format!(" --name {}", remote::quote(n.trim())));
        }
        if let Some(d) = days {
            cmd.push_str(&format!(" --days {d}"));
        }
        // 法则第 17 条: a machine's seat (any role), and which machine.
        if let Some(k) = kind {
            cmd.push_str(&format!(" --kind {}", remote::quote(k)));
        }
        if let Some(a) = agent.filter(|a| !a.trim().is_empty()) {
            cmd.push_str(&format!(" --agent {}", remote::quote(a.trim())));
        }
        let code = remote::exec_text(&endpoint, &self.identity()?, &self.known_hosts(), &cmd)?;
        Ok(format!("{}@{}", code.trim(), endpoint.address()))
    }

    /// Redeems an invitation with this device's key, then clones the
    /// teahouse. `code` may be the whole invitation (`TH-…@relay`); an
    /// explicit `relay` wins.
    pub fn redeem(
        &self,
        relay: Option<&str>,
        code: &str,
        name: Option<&str>,
        agent: Option<&str>,
    ) -> Result<model::HouseSummary> {
        let (code_part, endpoint) = invitation(relay, code)?;
        let identity = self.identity()?;
        let out = remote::exec_text(&endpoint, &identity, &self.known_hosts(), &{
            let mut cmd = format!("redeem {}", remote::quote(code_part));
            // Without a name, the relay uses the one in the invitation.
            if let Some(n) = name.map(str::trim).filter(|n| !n.is_empty()) {
                cmd.push_str(&format!(" --name {}", remote::quote(n)));
            }
            if let Some(a) = agent.filter(|a| !a.trim().is_empty()) {
                cmd.push_str(&format!(" --agent {}", remote::quote(a.trim())));
            }
            cmd
        })?;
        // An invitation names one teahouse; a pairing code every teahouse
        // where the other device sits (docs/zh/09-invite.md).
        let houses: Vec<String> = out
            .lines()
            .filter_map(|l| l.strip_prefix("house "))
            .map(|h| h.trim().to_string())
            .collect();
        if houses.is_empty() {
            return Err(Error::internal(format!(
                "unexpected answer from the relay: {out}"
            )));
        }
        let address = match &endpoint {
            remote::Endpoint::Local { root } => format!("teahouse-local:{}", root.display()),
            remote::Endpoint::Ssh { user, host, port } => format!("{user}@{host}:{port}"),
        };
        let mut first = None;
        for house in &houses {
            let summary = if self.house_ids()?.contains(house) {
                self.sync_house(house)?;
                self.snapshot(house)?.summary()?
            } else {
                self.join(&address, house)?
            };
            first.get_or_insert(summary);
        }
        Ok(first.expect("at least one teahouse"))
    }

    /// A pairing code for a new device (`TH-…@relay`, 10 minutes, once),
    /// good for every teahouse this device sits in at that relay.
    pub fn pair(&self, house: Option<&str>, name: Option<&str>) -> Result<String> {
        let house = match house {
            Some(h) => h.to_string(),
            None => self
                .house_ids()?
                .into_iter()
                .find(|h| self.snapshot(h).is_ok_and(|s| s.me.is_some()))
                .ok_or_else(|| {
                    Error::new(
                        Code::NotAMember,
                        "this device has no seat yet / 这台设备还没有座位",
                    )
                })?,
        };
        let snap = self.snapshot(&house)?;
        if snap.me.is_none() {
            return Err(Error::new(
                Code::NotAMember,
                "this device has no seat here / 这台设备在这里没有座位",
            )
            .with("house", house));
        }
        let (endpoint, _) = self.endpoint(&snap)?;
        let mut cmd = "pair".to_string();
        if let Some(n) = name.map(str::trim).filter(|n| !n.is_empty()) {
            cmd.push_str(&format!(" --name {}", remote::quote(n)));
        }
        let code = remote::exec_text(&endpoint, &self.identity()?, &self.known_hosts(), &cmd)?;
        Ok(format!("{}@{}", code.trim(), endpoint.address()))
    }

    /// Removes another of my devices, by name or `SHA256:` fingerprint: in
    /// one teahouse, or (without `house`) in every teahouse where I have it.
    /// Returns the teahouses it was removed from.
    pub fn unpair(&self, house: Option<&str>, device: &str) -> Result<Vec<String>> {
        let houses: Vec<String> = match house {
            Some(h) => vec![h.to_string()],
            // Look at each teahouse as the relay has it now: the device may
            // have been paired since this device last synced.
            None => self
                .house_ids()?
                .into_iter()
                .inspect(|h| {
                    let _ = self.sync_house(h);
                })
                .filter(|h| {
                    self.snapshot(h).is_ok_and(|s| {
                        s.my_devices().is_ok_and(|d| {
                            d.iter()
                                .any(|x| x.name == device || x.fingerprint == device)
                        })
                    })
                })
                .collect(),
        };
        if houses.is_empty() {
            return Err(
                Error::not_found(format!("no device {device:?} of yours / 没有这台设备"))
                    .with("device", device),
            );
        }
        let identity = self.identity()?;
        for h in &houses {
            let snap = self.snapshot(h)?;
            let (endpoint, remote_house) = self.endpoint(&snap)?;
            remote::exec_text(
                &endpoint,
                &identity,
                &self.known_hosts(),
                &format!("unpair {remote_house} {}", remote::quote(device)),
            )?;
            self.sync_house(h)?;
        }
        Ok(houses)
    }

    /// The name the host suggested in an invitation, to fill in the form
    /// before redeeming it (nothing is used up).
    pub fn invite_info(&self, relay: Option<&str>, code: &str) -> Result<Option<String>> {
        let (code_part, endpoint) = invitation(relay, code)?;
        let out = remote::exec_text(
            &endpoint,
            &self.identity()?,
            &self.known_hosts(),
            &format!("invite-info {}", remote::quote(code_part)),
        )?;
        Ok(out
            .lines()
            .find_map(|l| l.strip_prefix("name "))
            .map(|n| n.trim().to_string()))
    }

    /// A new name: one's own, or, for the host, any member's. The id stays.
    /// The relay writes it, as a guest may not touch the chart; returns the
    /// member's id.
    pub fn rename(&self, house: &str, name: &str, member: Option<&str>) -> Result<String> {
        if name.trim().is_empty() {
            return Err(Error::invalid("a name, please / 请写上名字").with("field", "name"));
        }
        let snap = self.snapshot(house)?;
        let Some(me) = snap.me.as_ref() else {
            return Err(Error::new(
                Code::NotAMember,
                "the relay does not know this device / Relay 不认识这台设备",
            ));
        };
        let member = member.filter(|m| !m.is_empty() && *m != me.id);
        if member.is_some() && me.role != teahouse_core::Role::Host {
            return Err(Error::new(
                Code::Forbidden,
                "only the host can rename someone else / 只有东家能改别人的名字",
            )
            .with("action", "rename"));
        }
        let (endpoint, remote_house) = self.endpoint(&snap)?;
        let mut cmd = format!(
            "rename {remote_house} --name {}",
            remote::quote(name.trim())
        );
        if let Some(m) = member {
            cmd.push_str(&format!(" --member {}", remote::quote(m)));
        }
        let id = remote::exec_text(&endpoint, &self.identity()?, &self.known_hosts(), &cmd)?;
        self.sync_house(house)?;
        Ok(id.trim().to_string())
    }

    /// The local file of an attachment, downloaded from the relay (and its
    /// hash checked) when this device does not have it yet.
    pub fn blob(&self, house: &str, id: &str) -> Result<PathBuf> {
        let snap = self.snapshot(house)?;
        match snap.blob_file(id) {
            Ok((path, _)) => Ok(path),
            Err(e) if e.code == Code::Offline => {
                let hash = snap.blob_hash(id)?;
                // Without a relay there is nowhere to fetch it from.
                let Ok((endpoint, remote_house)) = self.endpoint(&snap) else {
                    return Err(e);
                };
                let dir = self.root.join("blobs");
                std::fs::create_dir_all(&dir)?;
                let tmp = dir.join(format!(".download-{hash}"));
                let mut f = std::fs::File::create(&tmp)?;
                let r = remote::exec(
                    &endpoint,
                    &self.identity()?,
                    &self.known_hosts(),
                    &format!("blob-get {remote_house} {hash}"),
                    &mut std::io::empty(),
                    &mut f,
                );
                drop(f);
                let checked = r.and_then(|_| {
                    let data = std::fs::read(&tmp)?;
                    if teahouse_core::sha256::hex(&data) != hash {
                        return Err(Error::internal("the downloaded attachment does not match its hash / 下载的附件和哈希不符"));
                    }
                    Ok(())
                });
                if let Err(e) = checked {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(e);
                }
                let dest = dir.join(&hash);
                std::fs::rename(&tmp, &dest)?;
                Ok(dest)
            }
            Err(e) => Err(e),
        }
    }

    /// Exports a teahouse into a new folder under `to`; returns its path.
    pub fn export(&self, house: &str, to: &str) -> Result<String> {
        if to.trim().is_empty() {
            return Err(Error::invalid("where to? / 导出到哪里？").with("field", "to"));
        }
        let snap = self.snapshot(house)?;
        let today = teahouse_core::rules::format_stamp(sync::now())[..8].to_string();
        let dir = export::export(&snap, &self.root.join("blobs"), Path::new(to), &today)?;
        Ok(dir.to_string_lossy().into_owned())
    }

    fn drafts_dir(&self, house: &str) -> Result<PathBuf> {
        if !valid_house_id(house) {
            return Err(Error::not_found(format!("no teahouse {house:?}")).with("house", house));
        }
        Ok(self.root.join("drafts").join(house))
    }

    /// What people wrote that the relay refused, newest first.
    pub fn drafts(&self, house: &str) -> Result<Vec<model::Draft>> {
        let dir = self.drafts_dir(house)?;
        let mut out = Vec::new();
        let Ok(rd) = std::fs::read_dir(&dir) else {
            return Ok(out);
        };
        for e in rd.filter_map(|e| e.ok()) {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".json") else {
                continue;
            };
            let Ok(v) = serde_json::from_slice::<Value>(&std::fs::read(e.path())?) else {
                continue;
            };
            let args = &v["args"];
            let text = args["text"]
                .as_str()
                .map(str::to_string)
                .or_else(|| {
                    args["body"].as_array().map(|b| {
                        b.iter()
                            .filter_map(|s| s["text"].as_str())
                            .collect::<Vec<_>>()
                            .join(
                                "

",
                            )
                    })
                })
                .unwrap_or_default();
            let title = args["title"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| text.lines().next().unwrap_or("").chars().take(40).collect());
            let at: i64 = id
                .split('-')
                .next()
                .and_then(|t| t.parse().ok())
                .unwrap_or(0);
            let reasons: Vec<&str> = v["error"]["reasons"]
                .as_array()
                .map(|r| r.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            let reason = if reasons.is_empty() {
                v["error"]["message"].as_str().map(str::to_string)
            } else {
                Some(reasons.join(
                    "
",
                ))
            };
            out.push(model::Draft {
                id: id.to_string(),
                kind: v["command"].as_str().unwrap_or("").to_string(),
                title,
                text,
                when: teahouse_core::rules::format_rfc3339(at),
                reason,
            });
        }
        out.sort_by(|a, b| b.id.cmp(&a.id));
        Ok(out)
    }

    pub fn discard_draft(&self, house: &str, id: &str) -> Result<()> {
        let ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let path = self.drafts_dir(house)?.join(format!("{id}.json"));
        if !ok || !path.is_file() {
            return Err(Error::not_found(format!("no draft {id:?}")).with("id", id));
        }
        std::fs::remove_file(path)?;
        Ok(())
    }

    /// Keeps what someone wrote when the relay refused it; returns the path
    /// relative to the engine root.
    pub(crate) fn save_draft(
        &self,
        house: &str,
        command: &str,
        args: &Value,
        error: &Error,
    ) -> Result<String> {
        let rel = format!("drafts/{house}/{}-{command}.json", sync::now());
        let path = self.root.join(&rel);
        std::fs::create_dir_all(path.parent().expect("has a parent"))?;
        let draft = json!({ "command": command, "args": args, "error": error });
        std::fs::write(&path, serde_json::to_vec_pretty(&draft).expect("json"))?;
        Ok(rel)
    }

    /// Runs one command of docs/zh/b-commands.md and returns its envelope:
    /// `{ok: true, data}` or `{ok: false, error}`.
    pub fn call(&self, command: &str, args: Value) -> Value {
        match self.dispatch(command, args) {
            Ok(data) => json!({ "ok": true, "data": data }),
            Err(error) => json!({ "ok": false, "error": error }),
        }
    }

    fn dispatch(&self, command: &str, args: Value) -> Result<Value> {
        #[derive(Deserialize)]
        struct HouseArg {
            house: String,
        }
        #[derive(Deserialize)]
        struct MaybeHouse {
            house: Option<String>,
        }
        #[derive(Deserialize)]
        struct ProblemArg {
            house: String,
            problem: String,
        }
        #[derive(Deserialize)]
        struct ArchiveArg {
            house: String,
            view: String,
        }
        #[derive(Deserialize)]
        struct IdArg {
            house: String,
            id: String,
        }
        #[derive(Deserialize)]
        struct JoinArg {
            relay: String,
            house: String,
        }
        #[derive(Deserialize)]
        struct OpenProblemArg {
            house: String,
            title: String,
            #[serde(default)]
            body: Vec<SectionArg>,
        }
        #[derive(Deserialize)]
        struct SetStatusArg {
            house: String,
            problem: String,
            status: model::Status,
            owner: Option<String>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct AddWorkArg {
            house: String,
            problem: String,
            kind: WorkKindArg,
            title: String,
            text: Option<String>,
            from_path: Option<String>,
            url: Option<String>,
            note: Option<String>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct UpdateWorkArg {
            house: String,
            id: String,
            text: Option<String>,
            from_path: Option<String>,
            url: Option<String>,
            title: Option<String>,
            note: Option<String>,
        }
        #[derive(Deserialize)]
        struct UpdateProblemArg {
            house: String,
            problem: String,
            title: Option<String>,
            text: Option<String>,
        }
        #[derive(Deserialize)]
        struct UpdateNoticeArg {
            house: String,
            notice: String,
            title: Option<String>,
            text: Option<String>,
        }
        #[derive(Deserialize)]
        struct NoteArg {
            house: String,
            problem: Option<String>,
            notice: Option<String>,
            proposal: Option<String>,
            #[serde(default)]
            text: String,
            #[serde(default)]
            attachments: Vec<write::AttachmentArg>,
        }
        #[derive(Deserialize)]
        struct NoticeArg {
            house: String,
            title: String,
            text: String,
        }
        #[derive(Deserialize)]
        struct ProposeArg {
            house: String,
            problem: String,
            title: String,
            reason: Option<String>,
            changes: Vec<ChangeArg>,
        }
        #[derive(Deserialize)]
        struct ProposalArg {
            house: String,
            proposal: String,
            reason: Option<String>,
        }
        #[derive(Deserialize)]
        struct RoleArg {
            id: String,
            role: String,
        }
        #[derive(Deserialize)]
        struct SeatArg {
            house: String,
            remove: Option<String>,
            role: Option<RoleArg>,
        }
        fn parse<T: for<'de> Deserialize<'de>>(command: &str, v: &Value) -> Result<T> {
            let v = if v.is_null() { json!({}) } else { v.clone() };
            serde_json::from_value(v)
                .map_err(|e| Error::invalid(format!("{command}: bad arguments: {e}")))
        }
        fn to_value<T: serde::Serialize>(t: T) -> Result<Value> {
            serde_json::to_value(t).map_err(|e| Error::internal(e.to_string()))
        }
        let a = &args;
        match command {
            "houses" => to_value(self.houses()?),
            "inbox" => {
                let a: MaybeHouse = parse(command, a)?;
                to_value(self.inbox(a.house.as_deref())?)
            }
            "markSeen" => {
                #[derive(Deserialize)]
                struct MarkSeenArg {
                    house: String,
                    ids: Option<Vec<String>>,
                }
                let a: MarkSeenArg = parse(command, a)?;
                self.snapshot(&a.house)?.mark_seen(a.ids.as_deref())?;
                Ok(Value::Null)
            }
            "house" => {
                let a: HouseArg = parse(command, a)?;
                to_value(self.snapshot(&a.house)?.house()?)
            }
            "problem" => {
                let a: ProblemArg = parse(command, a)?;
                to_value(self.snapshot(&a.house)?.problem(&a.problem)?)
            }
            "archive" => {
                let a: ArchiveArg = parse(command, a)?;
                to_value(self.snapshot(&a.house)?.archive(&a.view)?)
            }
            "file" => {
                let a: IdArg = parse(command, a)?;
                to_value(self.snapshot(&a.house)?.file(&a.id)?)
            }
            "blob" => {
                let a: IdArg = parse(command, a)?;
                to_value(self.blob(&a.house, &a.id)?.to_string_lossy())
            }
            "export" => {
                #[derive(Deserialize)]
                struct ExportArg {
                    house: String,
                    to: String,
                }
                let a: ExportArg = parse(command, a)?;
                to_value(self.export(&a.house, &a.to)?)
            }
            "drafts" => {
                let a: HouseArg = parse(command, a)?;
                to_value(self.drafts(&a.house)?)
            }
            "discardDraft" => {
                let a: IdArg = parse(command, a)?;
                self.discard_draft(&a.house, &a.id)?;
                Ok(Value::Null)
            }
            "invite" => {
                #[derive(Deserialize)]
                struct InviteArg {
                    house: String,
                    #[serde(flatten)]
                    opts: InviteOptions,
                }
                let a: InviteArg = parse(command, a)?;
                to_value(self.invite(&a.house, &a.opts)?)
            }
            "redeem" => {
                #[derive(Deserialize)]
                struct RedeemArg {
                    relay: Option<String>,
                    code: String,
                    name: Option<String>,
                    agent: Option<String>,
                }
                let a: RedeemArg = parse(command, a)?;
                to_value(self.redeem(
                    a.relay.as_deref(),
                    &a.code,
                    a.name.as_deref(),
                    a.agent.as_deref(),
                )?)
            }
            "inviteInfo" => {
                #[derive(Deserialize)]
                struct InviteInfoArg {
                    relay: Option<String>,
                    code: String,
                }
                let a: InviteInfoArg = parse(command, a)?;
                let name = self.invite_info(a.relay.as_deref(), &a.code)?;
                Ok(json!({ "name": name }))
            }
            "rename" => {
                #[derive(Deserialize)]
                struct RenameArg {
                    house: String,
                    name: String,
                    member: Option<String>,
                }
                let a: RenameArg = parse(command, a)?;
                to_value(self.rename(&a.house, &a.name, a.member.as_deref())?)
            }
            "pair" => {
                #[derive(Deserialize)]
                struct PairArg {
                    house: Option<String>,
                    name: Option<String>,
                }
                let a: PairArg = parse(command, a)?;
                to_value(self.pair(a.house.as_deref(), a.name.as_deref())?)
            }
            "devices" => {
                let a: HouseArg = parse(command, a)?;
                to_value(self.snapshot(&a.house)?.my_devices()?)
            }
            "unpair" => {
                #[derive(Deserialize)]
                struct UnpairArg {
                    house: Option<String>,
                    device: String,
                }
                let a: UnpairArg = parse(command, a)?;
                to_value(self.unpair(a.house.as_deref(), &a.device)?)
            }
            "purgeBlob" => {
                let p: IdArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.purge_blob(&p.id, a)?)
            }
            "acceptHistory" | "keepHistory" => {
                let p: HouseArg = parse(command, a)?;
                to_value(self.choose_history(&p.house, command == "acceptHistory")?)
            }
            "sync" => {
                let a: MaybeHouse = parse(command, a)?;
                match a.house {
                    Some(h) => to_value(self.sync_house(&h)?),
                    None => {
                        let mut all = serde_json::Map::new();
                        for h in self.house_ids()? {
                            all.insert(h.clone(), to_value(self.sync_house(&h)?)?);
                        }
                        Ok(Value::Object(all))
                    }
                }
            }
            "join" => {
                let a: JoinArg = parse(command, a)?;
                to_value(self.join(&a.relay, &a.house)?)
            }
            "openProblem" => {
                let p: OpenProblemArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.open_problem(&p.title, &p.body, a)?)
            }
            "setStatus" => {
                let p: SetStatusArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.set_status(
                    &p.problem,
                    p.status,
                    p.owner.as_deref(),
                    a,
                )?)
            }
            "addWork" => {
                let p: AddWorkArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.add_work(
                    &p.problem,
                    p.kind,
                    Content {
                        title: Some(&p.title),
                        text: p.text.as_deref(),
                        from_path: p.from_path.as_deref(),
                        url: p.url.as_deref(),
                        note: p.note.as_deref(),
                    },
                    a,
                )?)
            }
            "updateWork" => {
                let p: UpdateWorkArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.update_work(
                    &p.id,
                    Content {
                        title: p.title.as_deref(),
                        text: p.text.as_deref(),
                        from_path: p.from_path.as_deref(),
                        url: p.url.as_deref(),
                        note: p.note.as_deref(),
                    },
                    a,
                )?)
            }
            "updateProblem" => {
                let p: UpdateProblemArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.update_problem(
                    &p.problem,
                    p.title.as_deref(),
                    p.text.as_deref(),
                    a,
                )?)
            }
            "note" => {
                let p: NoteArg = parse(command, a)?;
                if p.text.trim().is_empty() && p.attachments.is_empty() {
                    return Err(
                        Error::invalid("a post needs text / 留言不能为空").with("field", "text")
                    );
                }
                to_value(Writer::open(self, &p.house)?.note(
                    p.problem.as_deref(),
                    p.notice.as_deref(),
                    p.proposal.as_deref(),
                    &p.text,
                    &p.attachments,
                    a,
                )?)
            }
            "removeNote" => {
                let p: IdArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.remove_note(&p.id, a)?)
            }
            "postNotice" => {
                let p: NoticeArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.post_notice(&p.title, &p.text, a)?)
            }
            "updateNotice" => {
                let p: UpdateNoticeArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.update_notice(
                    &p.notice,
                    p.title.as_deref(),
                    p.text.as_deref(),
                    a,
                )?)
            }
            "propose" => {
                let p: ProposeArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.propose(
                    &p.problem,
                    &p.title,
                    p.reason.as_deref(),
                    &p.changes,
                    a,
                )?)
            }
            "withdraw" => {
                let p: ProposalArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.withdraw(&p.proposal, a)?)
            }
            "adopt" => {
                let p: ProposalArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.adopt(&p.proposal, a)?)
            }
            "decline" => {
                let p: ProposalArg = parse(command, a)?;
                to_value(Writer::open(self, &p.house)?.decline(
                    &p.proposal,
                    p.reason.as_deref(),
                    a,
                )?)
            }
            "seat" => {
                let p: SeatArg = parse(command, a)?;
                let role = p.role.as_ref().map(|r| (r.id.as_str(), r.role.as_str()));
                to_value(Writer::open(self, &p.house)?.seat(p.remove.as_deref(), role, a)?)
            }
            _ => {
                Err(Error::invalid(format!("unknown command {command:?}")).with("command", command))
            }
        }
    }
}
