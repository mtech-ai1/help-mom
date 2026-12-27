use std::time::{Duration, SystemTime};

use cyrano_configuration::{HelperId, KeyedAiProvider, Language, ShownName, UserProfile};
use cyrano_settings::{
    AccountProblem, AccountStatus, BoundTriggers, CloudAccount, Helper, HelperList, MicrophonePermission,
    MicrophoneTest, Pairing, PairingProgress, Permissions, PortalPermissions, ProviderKeyCheck, ProviderKeyVerdict,
    ScreenSharing, StartAtLogin, StartAtLoginProblem, VoiceSample, VoiceSampleReader,
};

pub(crate) const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// Everything outside the window, made up: a signed-out account, a provider
/// that accepts any key, four helpers, a granted microphone that hears a
/// steady voice, and a desktop portal that grants what it is asked.
pub(crate) struct MadeUpSystem {
    pub(crate) screen_recording: bool,
}

impl CloudAccount for MadeUpSystem {
    fn signed_in_email(&self) -> Option<String> {
        None
    }

    fn sign_in(&self, _language: Language) -> Result<(), AccountProblem> {
        Err(AccountProblem::SignedOut)
    }

    fn account_status(&self) -> Result<AccountStatus, AccountProblem> {
        Err(AccountProblem::SignedOut)
    }

    fn redeem_invitation(&self, _code: &str) -> Result<AccountStatus, AccountProblem> {
        Err(AccountProblem::UnknownInvitation)
    }

    fn sign_out(&self) -> Result<(), AccountProblem> {
        Ok(())
    }
}

impl ProviderKeyCheck for MadeUpSystem {
    fn check(&self, _keyed_ai_provider: KeyedAiProvider, _provider_key: &str) -> ProviderKeyVerdict {
        ProviderKeyVerdict::Accepted
    }
}

impl HelperList for MadeUpSystem {
    fn helpers(&self) -> Result<Vec<Helper>, String> {
        let days_ago = |days: u64| SystemTime::now() - Duration::from_secs(days * SECONDS_PER_DAY);
        // The last name is too long for its row, which cuts it short.
        let helpers = [
            ("דנה כהן", Some(days_ago(12))),
            ("Marco Rossi", None),
            ("נועה (Noa) לוי", Some(days_ago(400))),
            ("אלכסנדרה מרגלית רוזנברג־שטיינמץ מקיבוץ מעגן מיכאל", None),
        ];
        helpers
            .into_iter()
            .map(|(name, key_received_at)| {
                let name = ShownName::of_typed(name).ok_or("a made-up name is blank")?;
                Ok(Helper { id: HelperId::generate()?, name, photo: None, key_received_at })
            })
            .collect()
    }

    fn add(&self, _name: ShownName, _photo: Option<&[u8]>) -> Result<HelperId, String> {
        HelperId::generate()
    }

    fn edit(&self, _helper_id: HelperId, _name: ShownName, _photo: Option<&[u8]>) -> Result<(), String> {
        Ok(())
    }

    fn remove(&self, _helper_id: HelperId) -> Result<(), String> {
        Ok(())
    }

    fn pair(&self, _helper_id: HelperId) -> Box<dyn Pairing> {
        Box::new(MadeUpSystem { screen_recording: self.screen_recording })
    }

    fn user_profile(&self) -> Result<Option<UserProfile>, String> {
        Ok(ShownName::of_typed("רות לוי").map(|name| UserProfile { name, photo: None }))
    }

    fn set_user_profile(&self, _user_profile: UserProfile) -> Result<(), String> {
        Ok(())
    }
}

impl Pairing for MadeUpSystem {
    fn progress(&self) -> PairingProgress {
        PairingProgress::PairingCodeShown { pairing_code: "482913".to_string() }
    }
}

impl Permissions for MadeUpSystem {
    fn microphone(&self) -> MicrophonePermission {
        MicrophonePermission::Granted
    }

    fn request_microphone(&self) -> MicrophonePermission {
        MicrophonePermission::Granted
    }

    fn start_microphone_test(&self) -> Result<Box<dyn MicrophoneTest>, String> {
        Ok(Box::new(MadeUpSystem { screen_recording: self.screen_recording }))
    }

    fn screen_recording(&self) -> bool {
        self.screen_recording
    }

    fn open_microphone_settings(&self) {}

    fn request_screen_recording(&self) {}

    fn open_screen_recording_settings(&self) {}
}

impl MicrophoneTest for MadeUpSystem {
    fn level(&mut self) -> f32 {
        0.4
    }
}

impl PortalPermissions for MadeUpSystem {
    fn bind_shortcut(&self) -> Option<BoundTriggers> {
        Some(BoundTriggers { shortcut: Some("Press F12".to_string()) })
    }

    fn share_screen(&self) -> ScreenSharing {
        ScreenSharing::Shared
    }
}

impl StartAtLogin for MadeUpSystem {
    fn is_enabled(&self) -> Result<bool, String> {
        Ok(true)
    }

    fn set_enabled(&self, _enabled: bool) -> Result<(), StartAtLoginProblem> {
        Ok(())
    }
}

impl VoiceSampleReader for MadeUpSystem {
    fn read_aloud(&self, _voice_sample: VoiceSample) {}
}
