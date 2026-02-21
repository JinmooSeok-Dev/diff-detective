#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Action {
    Quit,
    NavigateUp,
    NavigateDown,
    NavigateLeft,
    NavigateRight,
    Select,
    Back,
    ToggleMark,
    SubmitAnswer,
    EnterCommandMode,
    CommandInput(char),
    CommandSubmit,
    CommandCancel,
    NextPuzzle,
    None,
}
