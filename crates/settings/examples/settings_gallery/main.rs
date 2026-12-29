//! Opens the settings window or the setup wizard on made-up data, without
//! the desktop app, the network, the keychain's keys or the system's
//! permissions, to look at a page in a language:
//!
//! ```text
//! cargo run -p cyrano-settings --example settings_gallery -- settings helpers he
//! cargo run -p cyrano-settings --example settings_gallery -- setup first-try en
//! ```
//!
//! The pages are named as `SettingsPage` and `SetupPage` name them, in
//! lower case with hyphens; the language is the configuration file's code of
//! it. The made-up helpers and memory have Hebrew and Latin names and
//! sentences, so that a page shows both directions of text in any language.
//!
//! The provider key's field shows only where the keychain can be read. A
//! build with `--features cyrano-configuration/development-secrets` reads
//! the key from the file `openai` or `gemini` of the directory that
//! `CYRANO_DEVELOPMENT_SECRETS_DIRECTORY` names, instead of the keychain.
//!
//! Without a display, `xvfb-run` shows the window and ImageMagick's
//! `import -window root` takes its picture; `xdotool` clicks and types in
//! it, once `xdotool windowfocus` has given it the keyboard.

mod made_up_system;

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use cyrano_configuration::ConfigurationDirectory;
use cyrano_memory::{AiSupportSessionEnding, Memory};
use cyrano_settings::{
    BoundTriggers, Permissions, PortalPermissions, SettingsPage, SettingsWindowCapabilities, SetupPage,
    SetupWizardCapabilities, run_settings_window, run_setup_wizard,
};

use crate::made_up_system::{MadeUpSystem, SECONDS_PER_DAY};

const USAGE: &str = "usage: settings_gallery <settings|setup> <page> <language code>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [window, page_name, language_code] = arguments.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let outcome = tempfile::tempdir().map_err(|error| error.to_string()).and_then(|home| {
        write_made_up_files(home.path(), language_code)?;
        match window.as_str() {
            "settings" => {
                let settings_page = page_named(&SettingsPage::ALL, page_name)?;
                let (_settings_window_requests, received_requests) = mpsc::channel();
                let bound_triggers = BoundTriggers::default();
                let capabilities = settings_window_capabilities();
                run_settings_window(
                    home.path().to_path_buf(),
                    capabilities,
                    settings_page,
                    None,
                    bound_triggers,
                    received_requests,
                )
                .map(|_| ())
            }
            "setup" => {
                let setup_page = page_named(&SetupPage::ALL, page_name)?;
                run_setup_wizard(home.path().to_path_buf(), setup_wizard_capabilities(setup_page), setup_page)
                    .map(|_| ())
            }
            _ => Err(USAGE.to_string()),
        }
    });
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("settings gallery: {problem}");
            ExitCode::FAILURE
        }
    }
}

/// The page of `pages` that `page_name` names: `first-try` is `FirstTry`.
fn page_named<Page: Copy + std::fmt::Debug>(pages: &[Page], page_name: &str) -> Result<Page, String> {
    let squashed_name = page_name.replace('-', "");
    pages
        .iter()
        .copied()
        .find(|page| format!("{page:?}").eq_ignore_ascii_case(&squashed_name))
        .ok_or_else(|| format!("no page {page_name}: one of {pages:?}"))
}

/// Under `home`: a configuration in the language of `language_code`, with a
/// transcription model of the user's own, additional instructions in Hebrew
/// and in English, and a memory of two AI support sessions, one asked in
/// Hebrew.
fn write_made_up_files(home: &Path, language_code: &str) -> Result<(), String> {
    let configuration_directory = ConfigurationDirectory::of_home(home);
    let configuration_path = configuration_directory.configuration_file();
    let describe = |error: std::io::Error| format!("{}: {error}", configuration_path.display());
    std::fs::create_dir_all(configuration_path.parent().unwrap_or(home)).map_err(describe)?;
    let configuration = format!("language = \"{language_code}\"\nopenai_transcription_model = \"my-transcribe-1\"\n");
    std::fs::write(&configuration_path, configuration).map_err(describe)?;
    let additional_instructions =
        "המדפסת שלי היא HP DeskJet 2720, והיא מחוברת ב-Wi-Fi.\nI read my mail in Gmail, in Chrome.\n";
    std::fs::write(configuration_directory.additional_instructions_file(), additional_instructions)
        .map_err(describe)?;
    let memory =
        Memory::new(configuration_directory.memory_directory(), Some(Duration::from_secs(7 * SECONDS_PER_DAY)), false);
    let remembered = [
        (3 * 60 * 60, "איך שולחים תמונה ב-WhatsApp לנכדה שלי?", "המשתמשת שלחה תמונה מהגלריה דרך WhatsApp Web."),
        (
            2 * SECONDS_PER_DAY,
            "How do I make the text bigger in Chrome?",
            "The user zoomed Chrome to 125% with Ctrl and +.",
        ),
    ];
    for (seconds_ago, request, session_summary) in remembered {
        let memory_record = memory.start_record(SystemTime::now() - Duration::from_secs(seconds_ago));
        memory_record.keep_request(request);
        memory_record.keep_ending(AiSupportSessionEnding::Done);
        memory_record.keep_session_summary(session_summary);
    }
    Ok(())
}

fn settings_window_capabilities() -> SettingsWindowCapabilities {
    SettingsWindowCapabilities {
        cloud_account: Arc::new(MadeUpSystem { screen_recording: false }),
        provider_key_check: Arc::new(MadeUpSystem { screen_recording: false }),
        helper_list: Arc::new(MadeUpSystem { screen_recording: false }),
        permissions: Some(Arc::new(MadeUpSystem { screen_recording: false })),
        start_at_login: Arc::new(MadeUpSystem { screen_recording: false }),
        voice_sample_reader: Arc::new(MadeUpSystem { screen_recording: false }),
    }
}

/// The wizard's, for `setup_page`: under Wayland for the page of the desktop
/// portal's permissions, and with screen recording granted for every page
/// but the one that grants it, which the wizard would otherwise open on.
fn setup_wizard_capabilities(setup_page: SetupPage) -> SetupWizardCapabilities {
    let under_wayland = setup_page == SetupPage::PortalPermissions;
    let made_up_system = Arc::new(MadeUpSystem { screen_recording: setup_page != SetupPage::ScreenRecording });
    SetupWizardCapabilities {
        provider_key_check: made_up_system.clone(),
        permissions: (!under_wayland).then(|| made_up_system.clone() as Arc<dyn Permissions>),
        portal_permissions: under_wayland.then(|| made_up_system.clone() as Arc<dyn PortalPermissions>),
        configuration_ready: Box::new(|| {}),
    }
}
