use std::{fs, time::Instant};

use git2::{IndexAddOption, Repository, Signature};
use millisecond::{MillisecondFormatter, MillisecondOption, pretty::SecondsOptions::Separate};

fn commit_all_changes(repo: &Repository, message: &str) -> Result<git2::Oid, git2::Error> {
    // 1. Get the current index
    let mut index = repo.index()?;

    // 2. Add all modified/tracked files to the index (simulating 'git add -u')
    // To add specific files like 'some-file.rs', use index.add_path(&Path::new("some-file.rs"))?;
    index.add_all(["."], IndexAddOption::DEFAULT, None)?;
    index.write()?;

    // 3. Write the index contents to a tree object
    let tree_oid = index.write_tree()?;
    let tree = repo.find_tree(tree_oid)?;

    // 4. Get the current HEAD commit to use as the parent
    let head = repo.head()?;
    let parent_commit = repo.find_commit(head.target().unwrap())?;
    let parents = vec![&parent_commit];

    // 5. Create the commit
    let signature = &Signature::now("Alex Varughese", "alviac2186@gmail.com").unwrap();
    let commit_oid = repo.commit(
        Some("HEAD"), // Update HEAD to point to this new commit
        signature,    // Author
        signature,    // Committer
        message,      // Commit message
        &tree,        // The tree object created from the index
        &parents,     // Parent commits
    )?;

    Ok(commit_oid)
}

#[test]
#[ignore]
fn benchmark() -> Result<(), anyhow::Error> {
    // Check on correct branch
    let repo = Repository::open(".")?;
    let head = repo.head()?;
    let branch_name = head.shorthand()?;
    assert!(String::from(branch_name).contains("test"));

    // TODO: Create files
    assert!(false);

    let destination = "test-fs/benchmark-dest";
    let origin = "test-fs/benchmark-origin";

    fs::create_dir(origin)?;

    let start = Instant::now();
    backup::attempt_full_backup(destination, origin, false)?;
    let wet_duration = Instant::now() - start;
    let start = Instant::now();
    backup::attempt_update_backup(destination, false)?;
    let dry_duration = Instant::now() - start;

    //TODO: Modify files
    assert!(false);

    let start = Instant::now();
    backup::attempt_update_backup(destination, false)?;
    let damp_duration = Instant::now() - start;

    let duration_options = MillisecondOption {
        unit_count: Some(1),
        days_instead_of_years: false,
        dominant_only: false,
        format: millisecond::pretty::OutputFormat::Short,
        format_sub_milliseconds: false,
        separator: millisecond::pretty::Separator::Default,
        seconds: Separate,
    };

    let form_wet = wet_duration.pretty_with(duration_options);
    let form_dry = dry_duration.pretty_with(duration_options);
    let form_damp = damp_duration.pretty_with(duration_options);
    println!(
        "TEST CONCLUDED. Wet {}, Dry {}, Damp {}",
        form_wet, form_dry, form_damp
    );

    commit_all_changes(
        &repo,
        format!("Tested. W:{} D:{} A:{}", form_wet, form_dry, form_damp).as_str(),
    )?;

    Ok(())
}
