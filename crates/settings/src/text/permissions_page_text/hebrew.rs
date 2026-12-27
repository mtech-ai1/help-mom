use super::PermissionsPageText;

pub(crate) const HEBREW: PermissionsPageText = PermissionsPageText {
    title: "הרשאות",
    microphone: "מיקרופון",
    microphone_granted: "מאושר",
    microphone_denied: "לא מאושר",
    microphone_not_asked: "עדיין לא אושר",
    allow_microphone: "אישור גישה למיקרופון",
    microphone_test_failed: "לא ניתן להפעיל את המיקרופון",
    screen_recording: "הקלטת מסך",
    screen_recording_granted: "מאושר",
    screen_recording_denied: "לא מאושר",
    switch_on_in: "הפעילו את Cyrano תחת",
    // The second name stays macOS's English one until its Hebrew one is
    // checked on a Mac: a guessed name would match nothing on the screen.
    screen_recording_place: "פרטיות ואבטחה › Screen & System Audio Recording",
    open_system_settings: "פתיחת הגדרות המערכת",
    then_restart: "לאחר מכן הפעילו מחדש את Cyrano",
    restart: "הפעלה מחדש של Cyrano",
};
