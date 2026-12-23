//! Preliminary no-replace tree copy. Unresolved stages are retained for review.
use super::*;
use std::collections::BTreeMap;

const TREE: &str = "tree";
const TREE_STAGE: &str = ".fm-staging-tree-v1";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    kind: String,
    mode: u32,
    size: u64,
    mtime_ns: i64,
    sha256: String,
}

type Manifest = BTreeMap<String, Expected>;
type Stamps = BTreeMap<String, Stamp>;

fn check_directory(dir: &Dir, mount: Identity) -> Result<()> {
    let metadata = dir.0.metadata()?;
    if dir.id()?.mount != mount.mount
        || metadata.uid() != unsafe { libc::geteuid() }
        || metadata.mode() & 0o7777 != 0o700
    {
        return fail("directory outside private tree profile");
    }
    // SAFETY: query extended attribute name buffer length without writing.
    let length = unsafe { libc::flistxattr(dir.0.as_raw_fd(), std::ptr::null_mut(), 0) };
    if length < 0 {
        return Err(io::Error::last_os_error().into());
    }
    let mut names = vec![0u8; length as usize];
    if length > 0 {
        // SAFETY: buffer has the requested length; growth is reported as an error.
        let read =
            unsafe { libc::flistxattr(dir.0.as_raw_fd(), names.as_mut_ptr().cast(), names.len()) };
        if read < 0 {
            return Err(io::Error::last_os_error().into());
        }
        names.truncate(read as usize);
    }
    if names
        .split(|byte| *byte == 0)
        .any(|name| !name.is_empty() && name != b"btrfs.compression")
    {
        return fail("directory extended attributes outside tree profile");
    }
    Ok(())
}

fn inspect_tree(root: &Dir, manifest: &Manifest, sync: bool, gid: u32) -> Result<Stamps> {
    fn visit(
        dir: &Dir,
        prefix: &str,
        manifest: &Manifest,
        stamps: &mut Stamps,
        mount: Identity,
        sync: bool,
        gid: u32,
    ) -> Result<()> {
        check_directory(dir, mount)?;
        let before = stamp(&dir.0)?;
        let expected = manifest.get(prefix).ok_or("unexpected directory")?;
        if expected.kind != "directory"
            || expected.mode != before.mode
            || before.gid != gid
            || expected.mtime_ns != before.mtime * 1_000_000_000 + before.mtime_ns
        {
            return fail(format!("directory metadata mismatch: {prefix}"));
        }
        for name in dir.names()? {
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let expected = manifest
                .get(&path)
                .ok_or_else(|| format!("unexpected entry: {path}"))?;
            if expected.kind == "directory" {
                visit(&dir.sub(&name)?, &path, manifest, stamps, mount, sync, gid)?;
            } else {
                let file = dir.regular(&name)?;
                let original = stamp(&file)?;
                if expected.kind != "regular"
                    || original.id.mount != mount.mount
                    || !regular_supported(&file)?
                    || original.gid != gid
                    || original.mode != expected.mode
                    || original.len != expected.size
                    || original.mtime * 1_000_000_000 + original.mtime_ns != expected.mtime_ns
                    || hash_file(&file)? != expected.sha256
                    || stamp(&file)? != original
                {
                    return fail(format!("file content or metadata mismatch: {path}"));
                }
                if sync {
                    file.sync_all()?;
                }
                stamps.insert(path, original);
            }
        }
        if stamp(&dir.0)? != before {
            return fail(format!("directory changed: {prefix}"));
        }
        if sync {
            dir.sync()?;
        }
        stamps.insert(prefix.to_string(), before);
        Ok(())
    }
    let mut stamps = BTreeMap::new();
    visit(root, "", manifest, &mut stamps, root.id()?, sync, gid)?;
    if stamps.len() != manifest.len() || !manifest.keys().all(|path| stamps.contains_key(path)) {
        return fail("missing tree entries");
    }
    Ok(stamps)
}

pub(super) fn copy_tree(ctx: &Context) -> Result<()> {
    ctx.check_root()?;
    if !ctx.request.no_replace_supported {
        result("Unsupported", "None", "no-replace capability not qualified");
        return Ok(());
    }
    if Journal::load(Dir::open(&ctx.journal_path)?, &ctx.request_digest, false)?.is_some()
        || ctx.dst.exists(TREE_STAGE)?
    {
        return fail("existing tree journal or stage; preserve for review");
    }
    if ctx.dst.exists(TREE)? {
        result("Conflict", "None", "destination tree exists");
        return Ok(());
    }
    let journal_dir = Dir::open(&ctx.journal_path)?;
    let mut bytes = Vec::new();
    journal_dir
        .regular("tree-manifest.json")?
        .read_to_end(&mut bytes)?;
    if hash_bytes(&bytes)? != ctx.request.expected_sha256 {
        return fail("tree manifest checksum mismatch");
    }
    let manifest: Manifest = serde_json::from_slice(&bytes)?;
    if manifest
        .values()
        .try_fold(0u64, |total, entry| total.checked_add(entry.size))
        != Some(ctx.request.expected_size)
    {
        return fail("tree logical size mismatch");
    }
    let source = ctx.src.sub(TREE)?;
    if source.id()?.mount != ctx.src.id()?.mount {
        return fail("source tree crosses a mount boundary");
    }
    let source_gid = source.0.metadata()?.gid();
    let dest_gid = ctx.dst.0.metadata()?.gid();
    let originals = inspect_tree(&source, &manifest, false, source_gid)?;
    let mut journal = Journal {
        dir: journal_dir,
        record: Record {
            sequence: 0,
            request_digest: ctx.request_digest.clone(),
            state: "None".into(),
            source: stamp(&source.0)?,
            stage: None,
            staged_file: None,
            worker: None,
            verdict: None,
            reason: None,
        },
    };
    journal.save("ReserveIntent", None)?;
    ctx.dst.mkdir(TREE_STAGE)?;
    ctx.dst.sync()?;
    let stage = ctx.dst.sub(TREE_STAGE)?;
    if stage.id()?.mount != ctx.dst.id()?.mount {
        return fail("stage crosses a mount boundary");
    }
    journal.record.stage = Some(stage.id()?);
    journal.save("StageOwned", None)?;
    // The open directory descriptors pin both trees; rsync copies the directory contents.
    let source_path = source.proc_path().join("");
    let stage_path = stage.proc_path().join("");
    spawn_transfer(
        ctx,
        &mut journal,
        source_path,
        stage_path,
        "--recursive",
        None,
    )?;
    journal.save("Staged", None)?;
    let staged = inspect_tree(&stage, &manifest, true, dest_gid)?;
    journal.record.staged_file = Some(stamp(&stage.0)?);
    journal.save("Verified", None)?;
    ctx.dst.sync()?;
    journal.save_reason("StagingSynced", None, Some("PublishIntent"))?;
    if ctx.point("tree_before_publish")? {
        return fail("cancelled before tree publication; stage retained");
    }
    ctx.check_root()?;
    if ctx.src.sub(TREE)?.id()? != source.id()?
        || inspect_tree(&source, &manifest, false, source_gid)? != originals
        || ctx.dst.sub(TREE_STAGE)?.id()? != stage.id()?
        || inspect_tree(&stage, &manifest, false, dest_gid)? != staged
    {
        return fail("source or stage changed before publication");
    }
    ctx.dst.publish(TREE_STAGE, &ctx.dst, TREE)?;
    ctx.point("tree_after_publish")?;
    let published = ctx.dst.sub(TREE)?;
    if published.id()? != stage.id()? {
        return fail("published tree identity changed");
    }
    journal.save("Published", None)?;
    let published_stamps = inspect_tree(&published, &manifest, true, dest_gid)?;
    if staged.iter().any(|(path, expected)| {
        published_stamps
            .get(path)
            .is_none_or(|actual| actual.id != expected.id)
    }) {
        return fail("published tree member identities changed");
    }
    ctx.dst.sync()?;
    journal.save("DestinationDurable", None)?;
    journal.save("Finalized", Some("Copied"))?;
    result(
        "Copied",
        "Finalized",
        "verified and synchronized destination tree",
    );
    Ok(())
}
