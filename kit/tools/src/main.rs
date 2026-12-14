use anyhow::{Result, ensure};
use specctl::{config::WorkspacePaths, okf};
fn sha256(text: &str) -> Result<String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child.stdin.take().unwrap().write_all(text.as_bytes())?;
    let result = child.wait_with_output()?;
    ensure!(result.status.success(), "Cannot hash the reviewed document");
    Ok(String::from_utf8(result.stdout)?[..64].into())
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let kb_root = args.next().expect("Pass a knowledge directory");
    let profile = toml::from_str(include_str!("../../kb-profile/profile.toml"))?;
    let ws = WorkspacePaths {
        root: std::env::current_dir()?,
        profile,
        kb_root: kb_root.into(),
    };
    match args.next().as_deref() {
        Some("status") => return okf::print_status(&ws, "type", false, &[]),
        Some("stamp") => {
            let actor = args.next().expect("Expected human identifier");
            ensure!(
                actor.starts_with("human:")
                    && actor.len() > 6
                    && actor
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b":_-.".contains(&b)),
                "Invalid human actor"
            );
            let path = std::path::PathBuf::from(args.next().expect("Expected one target"))
                .canonicalize()?;
            let reviewed = args
                .next()
                .expect("Expected the explicitly reviewed SHA-256");
            ensure!(
                path.starts_with(ws.kb_root.canonicalize()?) && args.next().is_none(),
                "Expected one concept within the bundle"
            );
            let src = std::fs::read_to_string(&path)?;
            ensure!(
                sha256(&src)? == reviewed,
                "File differs from reviewed content"
            );
            ensure!(
                src.contains("\nx-spec-id: ") && !src.contains("\nverified:"),
                "Expected one unverified concept"
            );
            let result = (|| -> Result<()> {
                okf::stamp_targets(
                    &ws,
                    &actor,
                    None,
                    Some("stable"),
                    false,
                    std::slice::from_ref(&path),
                )?;
                let stamped = std::fs::read_to_string(&path)?;
                let hash = sha256(&stamped)?;
                let signed = stamped.replacen(
                    "\nx-spec-id:",
                    &format!("\nx-spec-reviewed-sha256: \"{hash}\"\nx-spec-id:"),
                    1,
                );
                std::fs::write(&path, signed)?;
                let post = okf::check_bundle(&ws, &[])?;
                ensure!(post.errors.is_empty(), "{}", post.errors.join("\n"));
                Ok(())
            })();
            if result.is_err() {
                std::fs::write(&path, src)?;
            }
            return result;
        }
        None => {}
        Some(_) => anyhow::bail!("Expected status or stamp"),
    }
    let scan = okf::check_bundle(&ws, &[])?;
    ensure!(scan.errors.is_empty(), "{}", scan.errors.join("\n"));
    for entry in &scan.knowledge_docs {
        let doc = &entry.doc;
        if doc
            .get_scalar("status")
            .is_some_and(|v| v.value == "stable")
        {
            ensure!(
                doc.get_stamps("verified")
                    .is_some_and(|a| a.iter().any(|s| s.by.value.starts_with("human:"))),
                "{} lacks human verification",
                entry.rel_path
            );
        }
    }
    println!(
        "OKF 0.3 validated {} knowledge documents",
        scan.knowledge_docs.len()
    );
    Ok(())
}
