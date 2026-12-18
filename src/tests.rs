use crate::{manager::*, source::*, windows::*};
use anyhow::Result;
use serde_json::json;
use std::{
    fs,
    io::{Cursor, Write},
    path::PathBuf,
};

#[test]
fn plugin_websites_use_project_pages_only() {
    for (file, expected) in [
        (DLL, FLUENT),
        (
            "CustomIconDashboarderPlugin.dll",
            "incognito1234/KeePass-Custom-Icon-Dashboarder",
        ),
        (
            "HaveIBeenPwnedPlugin.dll",
            "kapsiR/HaveIBeenPwnedKeePassPlugin",
        ),
        (
            "YetAnotherFaviconDownloader.plgx",
            "navossoc/KeePass-Yet-Another-Favicon-Downloader",
        ),
    ] {
        assert_eq!(
            website(file, None),
            Some(format!("https://github.com/{expected}"))
        );
    }
    assert_eq!(
        website("QRCODEGENERATOR.plgx", None).as_deref(),
        Some("https://keepass.info/plugins.html#qrcodegen")
    );
    let mut r = rule();
    r.feed.repo = "example/Custom".into();
    assert_eq!(
        website("Custom.dll", Some(&r)).as_deref(),
        Some("https://github.com/example/Custom")
    );
    r.feed.url = "https://example.org/plugin.dll".into();
    for bad in [
        "",
        "file:///example.dll",
        "owner/../path",
        "https://evil.test/x",
        "example/repo?raw=1",
    ] {
        r.feed.repo = bad.into();
        assert!(website("Custom.dll", Some(&r)).is_none());
    }
}

#[test]
fn confirmed_removal_preserves_other_files_and_history() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let plugins = root.join("Plugins");
    fs::create_dir(&plugins)?;
    fs::write(root.join("KeePass.exe"), b"fixture")?;
    fs::write(plugins.join(DLL), b"selected")?;
    fs::write(plugins.join("other.plgx"), b"other")?;
    fs::write(backup(&plugins.join(DLL)), b"previous")?;
    save(
        &root.join("state.json"),
        &serde_json::to_vec(&json!({"root":root,"rules":[rule()]}))?,
    )?;
    let view = dispatch(root, &json!({"op":"init"}))?;
    let selected = &view["state"]["items"][0];
    assert_eq!(selected["file"], DLL);
    assert!(
        dispatch(
            root,
            &json!({"op":"openWebsite","file":DLL,"website":"https://example.com"})
        )
        .is_err()
    );
    let q = json!({"op":"removePlugin","file":DLL,"root":root,"local":selected["local"],"confirmed":true});
    for (k, v) in [
        ("confirmed", json!(false)),
        ("file", json!("../x.dll")),
        ("root", json!(plugins)),
        ("local", json!(hash(b"stale"))),
    ] {
        let mut bad = q.clone();
        bad[k] = v;
        assert!(dispatch(root, &bad).is_err());
    }
    assert_eq!(
        dispatch(root, &json!({"op":"refresh"}))?["state"]["rule_count"],
        1
    );
    assert_eq!(read(&plugins.join(DLL))?, b"selected");
    let result = dispatch(root, &q)?;
    assert_eq!(result["state"]["rule_count"], 0);
    assert!(!plugins.join(DLL).exists());
    let dest = fs::read_dir(root.join("KPAU Removed Plugins"))?
        .next()
        .unwrap()?
        .path();
    assert_eq!(read(&dest)?, b"selected");
    assert_eq!(read(&backup(&plugins.join(DLL)))?, b"previous");
    assert_eq!(read(&plugins.join("other.plgx"))?, b"other");
    let view = dispatch(root, &json!({"op":"init"}))?;
    assert_eq!(view["state"]["items"].as_array().unwrap().len(), 1);
    assert!(
        view["state"]["history"][0]["text"]
            .as_str()
            .unwrap()
            .contains(dest.to_str().unwrap())
    );
    assert!(dispatch(root, &q).is_err());
    let untracked = json!({"op":"removePlugin","file":"other.plgx","root":root,"local":hash(b"other"),"confirmed":true});
    assert_eq!(dispatch(root, &untracked)?["state"]["items"], json!([]));
    Ok(())
}

#[test]
fn removal_does_not_clobber_recovery_or_elevate_custom_folder() -> Result<()> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let d = tempfile::tempdir()?;
    let root = d.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), b"fixture")?;
    let p = root.join("Plugins/Example.dll");
    fs::write(&p, b"first")?;
    let saved = remove_plugin(root, "Example.dll", &hash(b"first"), 1234, "system")?;
    fs::write(&p, b"second")?;
    assert!(remove_plugin(root, "Example.dll", &hash(b"second"), 1234, "system").is_err());
    let data = json!({"root":root,"file":"Example.dll","before":hash(b"second"),"stamp":5678});
    assert!(
        approve_removal(
            &URL_SAFE_NO_PAD.encode(serde_json::to_vec(&data)?),
            "system"
        )
        .is_err()
    );
    assert_eq!(read(&saved)?, b"first");
    assert_eq!(read(&p)?, b"second");
    Ok(())
}

#[test]
fn recovery_is_bound_to_root_hash_and_confirmed_file() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), b"fixture")?;
    let mut bytes = vec![0; 64];
    bytes[..8].copy_from_slice(&[0x19, 0x07, 0xd9, 0x65, 0x03, 0x05, 0xdd, 0x3d]);
    let file = "Example.plgx";
    let p = root.join("Plugins").join(file);
    fs::write(&p, &bytes)?;
    let digest = hash(&bytes);
    let source = json!({"url":"https://example.org/Example.plgx","pin":digest,"ver":"1.2"});
    save(
        &root.join("state.json"),
        &serde_json::to_vec(
            &json!({"root":root,"rules":[{"file":file,"feed":source,"mode":"ask","local":digest}]}),
        )?,
    )?;
    let result = dispatch(
        root,
        &json!({"root":root,"file":file,"local":digest,"op":"removePlugin","confirmed":true}),
    )?;
    let item = &result["state"]["removed"][0];
    assert_eq!(item["download"], true);
    assert_eq!(item["local"], true);
    let stamp = &item["stamp"];
    let mut q =
        json!({"root":root,"file":file,"op":"prepareRecovery","stamp":stamp,"download":true});
    let online = dispatch(root, &q)?;
    assert_eq!(online["review"]["source"], source["url"]);
    assert_eq!(online["review"]["digest"], digest);
    q["download"] = json!(false);
    let review = dispatch(root, &q)?["review"].clone();
    assert_eq!(review["legacy"], false);
    q["review"] = review;
    q["op"] = json!("recoverPlugin");
    assert!(dispatch(root, &q).is_err());
    q["confirmed"] = json!(true);
    for (key, v) in [
        ("root", json!(tmp.path().join("Plugins"))),
        ("file", json!("../a.dll")),
        ("stamp", json!(0)),
        ("review", json!({})),
    ] {
        let mut bad = q.clone();
        bad[key] = v;
        assert!(dispatch(root, &bad).is_err());
    }
    let saved = PathBuf::from(q["review"]["source"].as_str().unwrap());
    fs::write(&saved, b"changed")?;
    assert!(dispatch(root, &q).is_err());
    assert!(!p.exists());
    fs::write(&saved, &bytes)?;
    fs::write(&p, b"another file")?;
    assert!(dispatch(root, &q).is_err());
    assert_eq!(read(&p)?, b"another file");
    fs::remove_file(&p)?;
    let result = dispatch(root, &q)?;
    assert_eq!(result["state"]["removed"], json!([]));
    assert_eq!(result["state"]["rule_count"], 0);
    assert_eq!(read(&p)?, bytes);
    assert_eq!(read(&saved)?, bytes);
    assert!(dispatch(root, &q).is_err());
    Ok(())
}

#[test]
fn recover_legacy_files_with_explicit_review() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), b"fixture")?;
    save(
        &root.join("state.json"),
        &serde_json::to_vec(&json!({"root":root}))?,
    )?;
    let dir = recovery_folder(root);
    fs::create_dir(&dir)?;
    let mut bytes = vec![0; 64];
    bytes[..8].copy_from_slice(&[0x19, 0x07, 0xd9, 0x65, 0x03, 0x05, 0xdd, 0x3d]);
    for name in [
        "Test.plgx.123.disabled",
        "a.exe.456.disabled",
        "bad.txt.1.disabled",
        "bad.plgx.00.disabled",
    ] {
        fs::write(dir.join(name), &bytes)?;
    }
    let entries = dispatch(root, &json!({"op":"init"}))?;
    assert_eq!(entries["state"]["removed"].as_array().unwrap().len(), 1);
    let mut q =
        json!({"op":"prepareRecovery","root":root,"file":"Test.plgx","stamp":123,"download":false});
    let review = dispatch(root, &q)?;
    assert_eq!(review["review"]["legacy"], true);
    q["review"] = review["review"].clone();
    q["op"] = json!("recoverPlugin");
    q["confirmed"] = json!(true);
    dispatch(root, &q)?;
    assert_eq!(read(&root.join("Plugins/Test.plgx"))?, bytes);
    Ok(())
}
#[test]
#[ignore = "requires genuine DLL fixture and GitHub"]
fn live_recovery_download() -> Result<()> {
    let fixtures = PathBuf::from(std::env::var("KAU_FIXTURES")?);
    let tmp = tempfile::tempdir_in(&fixtures)?;
    let root = tmp.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), b"fixture")?;
    let dest = root.join("Plugins").join(DLL);
    fs::copy(fixtures.join("older.dll"), &dest)?;
    save(
        &root.join("state.json"),
        &serde_json::to_vec(&json!({"root":root}))?,
    )?;
    let result = dispatch(
        root,
        &json!({"op":"removePlugin","root":root,"file":DLL,"confirmed":true,"local":hash(&read(&dest)?)}),
    )?;
    let mut q = json!({"op":"prepareRecovery","file":DLL,"root":root,"stamp":result["state"]["removed"][0]["stamp"],"download":false});
    let local = dispatch(root, &q)?;
    assert_eq!(local["review"]["signature"], "Unsigned");
    fs::remove_file(local["review"]["source"].as_str().unwrap())?;
    q["download"] = json!(true);
    let preview = dispatch(root, &q)?;
    assert_eq!(
        preview["review"]["digest"],
        hash(&read(&fixtures.join(DLL))?)
    );
    q["review"] = preview["review"].clone();
    q["op"] = json!("recoverPlugin");
    q["confirmed"] = json!(true);
    dispatch(root, &q)?;
    assert_eq!(read(&dest)?, read(&fixtures.join(DLL))?);
    Ok(())
}
#[test]
#[ignore = "read-only scan of KPAU_INVENTORY_ROOT and live Favicon Extractor feed"]
fn live_inventory() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = PathBuf::from(std::env::var_os("KPAU_INVENTORY_ROOT").expect("fixture root"));
    fs::write(
        dir.path().join("state.json"),
        serde_json::to_vec(&json!({"root":root}))?,
    )?;
    let reply = dispatch(dir.path(), &json!({"op":"check"}))?;
    println!("{}", reply["message"]);
    assert_eq!(reply["state"]["issue"], serde_json::Value::Null);
    let rows = reply["state"]["items"].as_array().unwrap();
    for row in rows {
        println!(
            "{} {} {} {}",
            row["file"], row["current"], row["manual"], row["newer"]
        );
    }
    let favicon = rows
        .iter()
        .find(|row| row["file"] == "FaviconExtractor.dll")
        .expect("fixture plugin");
    assert!(favicon["manual"]["latest"].is_string() && favicon["manual"]["error"] == "");
    assert_eq!(favicon["pending"], false);
    assert_eq!(reply["state"]["rule_count"], 0);
    Ok(())
}
#[test]
fn discover_subfolder_names_do_not_enable_management() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let nested = root.join("Plugins/Example");
    fs::create_dir_all(&nested)?;
    fs::write(root.join("KeePass.exe"), b"test")?;
    fs::write(nested.join("Example.dll"), b"test")?;
    fs::write(nested.join("ignore.txt"), b"test")?;
    fs::write(
        root.join("state.json"),
        serde_json::to_vec(&json!({"root":root}))?,
    )?;
    let state = dispatch(root, &json!({"op":"init"}))?;
    assert_eq!(state["state"]["nestedFiles"], json!(["Example.dll"]));
    assert_eq!(state["state"]["items"], json!([]));
    assert!(target(root, "Example/Example.dll").is_err());
    Ok(())
}
#[test]
fn numerical_versions() {
    assert!(version("v1.10").unwrap() > version("1.9.2026.1023").unwrap());
    assert_eq!(version("v1.53").unwrap(), version("1.53.0.0").unwrap());
    for input in ["", "1.2.3.4.5", "latest", "v2.1-rc1", "1..1", "-1.2"] {
        assert!(version(input).is_err())
    }
}
#[test]
fn sources() {
    assert_eq!(
        repo("https://github.com/WestMc002/KeePass-Fluent-Theme/releases").unwrap(),
        FLUENT
    );
    for s in [
        "https://github.com.evil.com/w/a",
        "https://github.com/user/foo#foo",
        "foo/..",
        "./y",
        "user/@x",
        "test/a/b",
    ] {
        assert!(repo(s).is_err())
    }
    for s in [
        "http://example.org/p.dll",
        "https://127.0.0.1/p",
        "https://localhost/test",
        "https://a:b@example.com/foo",
    ] {
        assert!(
            resolve(&Feed {
                url: s.into(),
                ver: "2".into(),
                pin: "a".repeat(64),
                ..Default::default()
            })
            .is_err()
        )
    }
}
#[test]
fn paths() {
    for p in [
        "../x.dll",
        "a\\b.dll",
        "C:x.dll",
        "x.dll:alt",
        "xxx.exe",
        "a.dll ",
        "CON.dll",
        "com1.plgx",
        "A.ps1",
        ".dll",
    ] {
        assert!(!filename(p), "{p}")
    }
    assert!(filename("x.dll"));
    assert!(filename("KeePass.Test-1.PLGX"));
}
fn archive(names: &[&str]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for name in names {
        z.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"test").unwrap();
    }
    z.finish().unwrap().into_inner()
}
#[test]
fn zip_guard() {
    assert_eq!(
        extract(&archive(&["doc.txt", "bin/plugin.dll"]), "plugin.dll").unwrap(),
        b"test"
    );
    for files in [
        &["../plugin.dll"][..],
        &["bin/plugin.dll", "b/plugin.dll"],
        &["plugin.dll", "other.dll"],
        &["x.exe", "plugin.dll"],
        &["else.dll"],
        &["/plugin.dll"],
    ] {
        assert!(extract(&archive(files), "plugin.dll").is_err())
    }
}
#[test]
fn payload_guard() {
    for b in [vec![], vec![0; 300], b"MZ".to_vec(), b"<html>".to_vec()] {
        assert!(payload(&b, DLL).is_err());
        assert!(payload(&b, "Test.plgx").is_err())
    }
    assert_eq!(
        hash(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
#[test]
fn atomic_save_and_discovery() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), [])?;
    let p = root.join("Plugins").join(DLL);
    save(&p, b"one")?;
    save(&p, b"two")?;
    assert_eq!(read(&p)?, b"two");
    assert!(target(root, "../bad.dll").is_err());
    assert!(target(root, "None.dll").is_err());
    save(
        &root.join("state.json"),
        &serde_json::to_vec(&State {
            root: root.into(),
            ..Default::default()
        })?,
    )?;
    let view = dispatch(root, &json!({"op":"init"}))?;
    assert_eq!(view["state"]["items"][0]["hint"], FLUENT);
    assert!(view["state"]["items"][0]["rule"].is_null());
    Ok(())
}
#[test]
fn lock_and_corrupt_state() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path();
    let lock = fs::File::create(p.join("KAU.lock"))?;
    lock.lock()?;
    assert!(dispatch(p, &json!({"op":"init"})).is_err());
    drop(lock);
    fs::write(p.join("state.json"), "invalid")?;
    assert!(dispatch(p, &json!({"op":"init"})).is_err());
    assert_eq!(read(&p.join("state.json"))?, b"invalid");
    Ok(())
}
#[test]
#[ignore = "requires two genuine DLLs and GitHub access"]
fn live_roundtrip() -> Result<()> {
    let fixtures = PathBuf::from(std::env::var("KAU_FIXTURES")?);
    let old = read(&fixtures.join("older.dll"))?;
    let new = read(&fixtures.join(DLL))?;
    payload(&old, DLL)?;
    payload(&new, DLL)?;
    payload(&read(&fixtures.join("EUC.plgx"))?, "EUC.plgx")?;
    let d = tempfile::tempdir_in(&fixtures)?;
    let root = d.path();
    let folder = root.join("Plugins");
    fs::create_dir(&folder)?;
    fs::copy(
        fixtures.join("native/KeePass.exe"),
        root.join("KeePass.exe"),
    )?;
    let dest = folder.join(DLL);
    save(&dest, &old)?;
    assert_eq!(file_version(&dest), "1.52");
    assert_eq!(signature(&dest), "Unsigned");
    let feed = Feed {
        repo: FLUENT.into(),
        asset: DLL.into(),
        ..Default::default()
    };
    let r = resolve(&feed)?;
    let expected_version = file_version(&fixtures.join(DLL));
    println!(
        "Testing {} against independent fixture {}",
        r.tag, expected_version
    );
    assert_eq!(version(&r.tag)?, version(&expected_version)?);
    assert_eq!(r.digest, hash(&new));
    let mut bad = r.clone();
    bad.digest = hash(&old);
    assert!(download(&feed, DLL, &bad).is_err());
    let f = Rule {
        file: DLL.into(),
        feed,
        mode: "auto".into(),
        local: hash(&old),
        installed: "1.52".into(),
        ..Default::default()
    };
    let mut state = State {
        root: root.into(),
        rules: vec![f],
        hours: 24,
        ..Default::default()
    };
    save(&root.join("state.json"), &serde_json::to_vec(&state)?)?;
    let first = dispatch_with_status(root, &json!({"op":"scheduled"}), |_| "ready")?;
    assert!(first["message"].as_str().unwrap().contains("1 available"));
    assert_eq!(hash(&read(&dest)?), hash(&old));
    state.auto_plugins = true;
    save(&root.join("state.json"), &serde_json::to_vec(&state)?)?;
    let blocked = dispatch_with_status(root, &json!({"op":"scheduled"}), |_| "mismatch")?;
    assert_eq!(blocked["message"], "Windows schedule unavailable");
    let checked = dispatch_with_status(root, &json!({"op":"foreground"}), |_| "missing")?;
    assert!(checked["message"].as_str().unwrap().contains("1 available"));
    assert_eq!(hash(&read(&dest)?), hash(&old));
    assert!(!backup(&dest).exists());
    let again = dispatch_with_status(root, &json!({"op":"foreground"}), |_| "missing")?;
    assert!(again["message"].is_null());
    let result = dispatch_with_status(root, &json!({"op":"scheduled"}), |_| "ready")?;
    assert!(result["message"].as_str().unwrap().contains("1 available"));
    assert_eq!(hash(&read(&dest)?), hash(&old));
    assert!(!backup(&dest).exists());
    let report = crate::background::Report {
        at: crate::background::clock(),
        release: Some(r.clone()),
    };
    assert!(state.import_report(report.clone())?);
    assert!(!state.import_report(report)?);
    assert_eq!(hash(&read(&dest)?), hash(&old));
    dispatch(
        root,
        &json!({"op":"update","file":DLL,"local":hash(&old),"digest":r.digest}),
    )?;
    assert_eq!(hash(&read(&dest)?), hash(&new));
    assert_eq!(hash(&read(&backup(&dest))?), hash(&old));
    assert_eq!(file_version(&dest), expected_version);
    save(&backup(&dest), b"damaged")?;
    assert!(dispatch(root, &json!({"op":"restore","file":DLL,"local":hash(&new)})).is_err());
    assert_eq!(hash(&read(&dest)?), hash(&new));
    save(&backup(&dest), &old)?;
    let ans = dispatch(root, &json!({"op":"restore","file":DLL,"local":hash(&new)}))?;
    assert_eq!(hash(&read(&dest)?), hash(&old));
    assert_eq!(ans["state"]["items"][0]["rule"]["mode"], "ask");
    Ok(())
}
fn rule() -> Rule {
    Rule {
        file: DLL.into(),
        installed: "1.52".into(),
        mode: "auto".into(),
        feed: Feed {
            repo: FLUENT.into(),
            asset: DLL.into(),
            ..Default::default()
        },
        latest: Some(Release {
            tag: "v1.53".into(),
            ..Default::default()
        }),
        ..Default::default()
    }
}
#[test]
fn exit_request_needs_current_approved_update() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), b"fixture")?;
    let file = root.join("Plugins").join(DLL);
    fs::write(&file, b"old")?;
    assert_eq!(plugins_folder(root)?, root.join("Plugins"));
    assert!(!supports_exit(root));
    assert!(request_exit(root).is_err());
    let mut r = rule();
    r.local = hash(b"old");
    r.latest.as_mut().unwrap().digest = hash(b"new");
    let state = State {
        root: root.into(),
        rules: vec![r],
        ..Default::default()
    };
    let store = root.join("state.json");
    let before = serde_json::to_vec(&state)?;
    save(&store, &before)?;
    let mut q = json!({"op":"prepareUpdate","file":DLL,"local":hash(b"old"),"digest":hash(b"new")});
    assert_eq!(dispatch(root, &q)?["running"], false);
    q["op"] = json!("closeKeePass");
    assert!(dispatch(root, &q).is_err());
    q["confirmed"] = json!(true);
    assert_eq!(dispatch(root, &q)?["requested"], false);
    assert_eq!(
        dispatch(root, &json!({"op":"exitStatus"}))?["running"],
        false
    );
    q["digest"] = json!(hash(b"unexpected"));
    assert!(dispatch(root, &q).is_err());
    q["digest"] = json!(hash(b"new"));
    fs::write(&file, b"changed")?;
    assert!(dispatch(root, &q).is_err());
    assert_eq!(read(&store)?, before);
    assert_eq!(read(&file)?, b"changed");
    assert!(plugins_folder(&root.join("Plugins")).is_err());
    Ok(())
}
#[test]
fn stale_or_unrequested_reports_do_not_mutate_state() -> Result<()> {
    let mut state = State {
        rules: vec![rule()],
        last_fluent_check: 42,
        ..Default::default()
    };
    let mut report = crate::background::Report {
        at: 41,
        release: None,
    };
    assert!(!state.import_report(report.clone())?);
    report.at = u64::MAX;
    assert!(!state.import_report(report.clone())?);
    report.at = 43;
    state.rules[0].mode = "off".into();
    assert!(!state.import_report(report)?);
    assert!(state.history.is_empty());
    assert_eq!(state.last_report, 0);
    Ok(())
}
#[test]
fn only_the_approved_fluent_source() {
    let mut r = rule();
    assert!(r.validate().is_ok());
    r.feed.repo = "someone/another".into();
    assert!(r.validate().is_err());
    let mut r = rule();
    r.feed.asset = "other.dll".into();
    assert!(r.validate().is_err());
    let mut r = rule();
    r.feed.beta = true;
    assert!(r.validate().is_err());
}
#[test]
fn no_downgrade_or_unknown_automatic_tag() {
    let mut r = rule();
    assert!(r.pending());
    for tag in ["1.52", "v1.52.0", "1.51.2026.1003", "v1.99-preview"] {
        r.latest.as_mut().unwrap().tag = tag.into();
        assert!(!r.pending());
    }
    r.installed = "unknown".into();
    assert!(r.validate().is_err());
}
#[test]
fn reject_automatic_for_manual_sources() {
    let mut r = rule();
    r.file = "Custom.plgx".into();
    r.feed = Feed {
        url: "https://example.org/custom.plgx".into(),
        ver: "2".into(),
        pin: "b".repeat(64),
        ..Default::default()
    };
    assert!(r.validate().is_err());
    r.mode = "ask".into();
    assert!(r.validate().is_ok());
    assert!(resolve(&r.feed).is_ok());
}
#[test]
fn disabled_schedule_skips_checks() -> Result<()> {
    let d = tempfile::tempdir()?;
    let dir = d.path();
    let p = dir.join("state.json");
    let state = State {
        rules: vec![rule()],
        ..Default::default()
    };
    let bytes = serde_json::to_vec(&state)?;
    save(&p, &bytes)?;
    assert_eq!(
        dispatch(dir, &json!({"op":"scheduled"}))?["message"],
        "Schedule disabled"
    );
    assert_eq!(read(&p)?, bytes);
    Ok(())
}
#[test]
fn disabled_sources_and_local_changes() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), [])?;
    let target_file = root.join("Plugins").join(DLL);
    fs::write(&target_file, b"test")?;
    let mut r = rule();
    r.mode = "off".into();
    r.local = hash(b"test");
    let state = State {
        root: root.into(),
        rules: vec![r],
        hours: 6,
        ..Default::default()
    };
    save(&root.join("state.json"), &serde_json::to_vec(&state)?)?;
    assert!(
        dispatch_with_status(root, &json!({"op":"scheduled"}), |_| "ready")?["message"]
            .as_str()
            .unwrap()
            .starts_with("Checked 0")
    );
    fs::write(&target_file, b"replacement")?;
    let res = dispatch(root, &json!({"op":"refresh"}))?;
    assert_eq!(res["state"]["items"][0]["changed"], true);
    assert_eq!(res["state"]["items"][0]["pending"], false);
    assert_eq!(read(&target_file)?, b"replacement");
    Ok(())
}
#[test]
fn refuse_mismatched_download_before_replacement() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), [])?;
    let target_file = root.join("Plugins").join(DLL);
    fs::write(&target_file, b"test")?;
    let s = Swap {
        root: root.into(),
        file: DLL.into(),
        before: PriorFile::Installed(hash(b"test")),
        after: hash(b"expected"),
        origin: FLUENT.into(),
        version: "1.53".into(),
        rollback: false,
        stage: PathBuf::new(),
    };
    assert!(s.apply(b"wrong").is_err());
    assert_eq!(read(&target_file)?, b"test");
    assert!(!backup(&target_file).exists());
    Ok(())
}

#[test]
#[ignore = "requires GitHub access"]
fn live_packages() -> Result<()> {
    let feed = Feed {
        repo: FLUENT.into(),
        asset: "KeePass-Fluent-Theme-{version}.zip".into(),
        ..Default::default()
    };
    let release = resolve(&feed)?;
    let bytes = download(&feed, DLL, &release)?;
    payload(&bytes, DLL)?;
    let direct = Feed {
        repo: FLUENT.into(),
        asset: DLL.into(),
        ..Default::default()
    };
    assert_eq!(hash(&bytes), resolve(&direct)?.digest);
    let plgx = "EarlyUpdateCheck.plgx";
    let second = Feed {
        repo: suggestion(plgx).into(),
        asset: plgx.into(),
        ..Default::default()
    };
    let r = resolve(&second)?;
    payload(&download(&second, plgx, &r)?, plgx)?;
    Ok(())
}

#[test]
fn opt_out_and_case_rename_offline() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path();
    fs::create_dir(p.join("Plugins"))?;
    fs::write(p.join("KeePass.exe"), [])?;
    fs::write(p.join("Plugins/Test.plgx"), b"test")?;
    let mut r = rule();
    r.file = "TEST.plgx".into();
    r.feed.repo = "unavailable/test".into();
    r.feed.asset = "Test.plgx".into();
    r.local = hash(b"test");
    let file = p.join("state.json");
    save(
        &file,
        &serde_json::to_vec(&json!({"root":p,"rules":[r],"hours":6}))?,
    )?;
    let view = dispatch(p, &json!({"op":"init"}))?;
    assert_eq!(view["state"]["auto_plugins"], false);
    assert_eq!(view["state"]["auto_app"], false);
    let request = json!({"op":"rule","mode":"ask","current":r.installed,"file":"Test.plgx","feed":r.feed,"local":r.local});
    let view = dispatch(p, &request)?;
    assert_eq!(view["state"]["rule_count"], 1);
    assert_eq!(view["state"]["items"][0]["rule"]["mode"], "ask");
    let preferences = json!({"op":"settings","hours":6,"auto_plugins":true,"auto_app":true});
    dispatch(p, &preferences)?;
    let view = dispatch(p, &json!({"op":"init"}))?;
    assert_eq!(view["state"]["auto_plugins"], true);
    assert_eq!(view["state"]["auto_app"], true);
    dispatch(
        p,
        &json!({"op":"settings","hours":6,"auto_plugins":false,"auto_app":false}),
    )?;
    assert_eq!(dispatch(p, &json!({"op":"appCheck"}))?, json!({}));
    fs::remove_file(p.join("Plugins/Test.plgx"))?;
    let view = dispatch(p, &json!({"op":"refresh"}))?;
    assert_eq!(view["state"]["items"][0]["missing"], true);
    assert_eq!(view["state"]["auto_plugins"], false);
    let view = dispatch(p, &json!({"op":"remove","file":"test.PLGX"}))?;
    assert_eq!(view["state"]["rule_count"], 0);
    Ok(())
}
#[test]
fn github_is_the_default_but_update_checks_are_opt_in() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path();
    let expected = "https://github.com/cantwalkwontrun/KPAU/releases/latest/download/";
    let first = State::load(p)?;
    assert_eq!(first.app_feed, expected);
    assert!(!first.auto_app);
    assert!(first.rules.is_empty());
    assert!(first.history.is_empty() && first.removed.is_empty());
    assert!(!first.auto_plugins);
    assert_eq!(first.hours, 0);
    assert_eq!(first.last_report, 0);
    assert_eq!(first.last_check_epoch, 0);
    assert_eq!(first.last_fluent_check, 0);
    assert_eq!(first.theme, "system");
    crate::self_update::validate(&first.app_feed)?;
    save(&p.join("state.json"), br#"{"hours":0}"#)?;
    let view = dispatch(p, &json!({"op":"init"}))?;
    assert_eq!(view["state"]["app_feed"], expected);
    assert_eq!(view["state"]["github_feed"], expected);
    assert_eq!(view["state"]["auto_app"], false);
    assert_eq!(dispatch(p, &json!({"op":"appCheck"}))?, json!({}));
    dispatch(p, &json!({"op":"settings","hours":0,"auto_app":true}))?;
    let saved = State::load(p)?;
    assert!(saved.auto_app);
    assert_eq!(saved.app_feed, expected);
    Ok(())
}
#[test]
fn explicit_local_and_custom_feeds_survive_restart_and_settings_changes() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path();
    for source in ["", "https://example.org/releases/"] {
        let pref = json!({"app_feed":source,"auto_app":true});
        save(&p.join("state.json"), &serde_json::to_vec(&pref)?)?;
        assert_eq!(State::load(p)?.app_feed, source);
        for enabled in [false, true] {
            dispatch(
                p,
                &json!({"op":"settings","theme":"dark","hours":0,"auto_app":enabled}),
            )?;
            let loaded = State::load(p)?;
            assert_eq!(loaded.app_feed, source);
            assert_eq!(loaded.auto_app, enabled);
        }
    }
    Ok(())
}
#[test]
fn conflicting_rules_are_disabled() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path();
    fs::create_dir(p.join("Plugins"))?;
    fs::write(p.join("KeePass.exe"), [])?;
    let mut other = rule();
    other.file = DLL.to_uppercase();
    save(
        &p.join("state.json"),
        &serde_json::to_vec(&json!({"root":p,"rules":[rule(),other]}))?,
    )?;
    let view = dispatch(p, &json!({"op":"init"}))?;
    assert_eq!(view["state"]["rule_count"], 1);
    assert_eq!(view["state"]["items"][0]["rule"]["mode"], "off");
    Ok(())
}

#[test]
fn failed_replace_keeps_previous_backup() -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let d = tempfile::tempdir()?;
    let root = d.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), [])?;
    let file = "Plugin.plgx";
    let dest = root.join("Plugins").join(file);
    fs::write(&dest, b"old")?;
    fs::write(backup(&dest), b"prior")?;
    let mut data = vec![0x19, 0x07, 0xd9, 0x65, 0x03, 0x05, 0xdd, 0x3d];
    data.resize(80, 1);
    let swap = Swap {
        root: root.into(),
        file: file.into(),
        before: PriorFile::Installed(hash(b"old")),
        after: hash(&data),
        origin: String::new(),
        version: "2".into(),
        rollback: false,
        stage: PathBuf::new(),
    };
    for locked in [&dest, &backup(&dest)] {
        let _handle = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(locked)?;
        assert!(swap.apply(&data).is_err());
        assert_eq!(read(&dest)?, b"old");
        assert_eq!(read(&backup(&dest))?, b"prior");
    }
    swap.apply(&data)?;
    assert_eq!(read(&dest)?, data);
    assert_eq!(read(&backup(&dest))?, b"old");
    Ok(())
}

#[test]
fn settings_error_reports_actual_persisted_state() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let p = dir.path();
    let previous = json!({"hours":6,"auto_plugins":true,"auto_app":false,"theme":"light","notify":true,"rules":[rule()]});
    save(&p.join("state.json"), &serde_json::to_vec(&previous)?)?;
    let reply = dispatch(
        p,
        &json!({"op":"settings","hours":6,"auto_plugins":false,"auto_app":true,"app_feed":"http://example.net/bad/","theme":"dark"}),
    )?;
    assert!(reply["error"].is_string());
    assert_eq!(reply["saved"]["auto_plugins"], false);
    assert_eq!(reply["saved"]["theme"], "light");
    let saved: State = serde_json::from_slice(&read(&p.join("state.json"))?)?;
    assert_eq!(saved.rules.len(), 1);
    assert_eq!(saved.hours, 6);
    assert!(!saved.auto_plugins && !saved.auto_app);
    Ok(())
}
#[test]
fn foreground_respects_saved_off_and_recent_checks() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    for (hours, last_check_epoch) in [
        (0, 0),
        (
            1,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
        ),
    ] {
        let state = State {
            hours,
            last_check_epoch,
            rules: vec![rule()],
            auto_plugins: true,
            ..Default::default()
        };
        let bytes = serde_json::to_vec(&state)?;
        save(&dir.join("state.json"), &bytes)?;
        let reply = dispatch(dir, &json!({"op":"foreground"}))?;
        assert!(reply["message"].is_null());
        assert_eq!(read(&dir.join("state.json"))?, bytes);
    }
    Ok(())
}
#[test]
fn plugin_folder_hint_does_not_create_files() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    assert_eq!(plugin_access(root), None);
    fs::create_dir(root.join("Plugins"))?;
    fs::write(root.join("KeePass.exe"), [])?;
    assert_eq!(plugin_access(root), Some(true));
    assert_eq!(fs::read_dir(root.join("Plugins"))?.count(), 0);
    Ok(())
}

#[test]
#[ignore = "needs a fresh protected checker result, older Fluent Theme fixture and GitHub release download"]
fn live_checked_release_without_api() -> Result<()> {
    let fixtures = PathBuf::from(std::env::var("KAU_FIXTURES")?);
    let report = crate::background::Report::load().expect("Missing service report");
    let release = report.release.as_ref().expect("No service release").clone();
    assert!(report.confirms(&release, crate::background::clock()));
    let previous = read(&fixtures.join("older.dll"))?;
    let dir = tempfile::tempdir_in(&fixtures)?;
    let root = dir.path();
    fs::create_dir(root.join("Plugins"))?;
    fs::copy(
        fixtures.join("native/KeePass.exe"),
        root.join("KeePass.exe"),
    )?;
    let file = root.join("Plugins").join(DLL);
    save(&file, &previous)?;
    let mut r = rule();
    r.local = hash(&previous);
    r.installed = file_version(&file);
    r.latest = Some(release.clone());
    let state = State {
        root: root.into(),
        rules: vec![r],
        ..Default::default()
    };
    save(&root.join("state.json"), &serde_json::to_vec(&state)?)?;
    let query = json!({"op":"update","file":DLL,"local":hash(&previous),"digest":release.digest});
    let ans = dispatch(root, &query)?;
    println!("{}", ans["message"]);
    assert_eq!(hash(&read(&file)?), release.digest);
    assert_eq!(version(&file_version(&file))?, version(&release.tag)?);
    assert_eq!(read(&backup(&file))?, previous);
    dispatch(
        root,
        &json!({"op":"restore","file":DLL,"local":release.digest}),
    )?;
    assert_eq!(read(&file)?, previous);
    println!(
        "Verified backup, restoration and downloaded SHA-256 {}",
        release.digest
    );
    Ok(())
}
