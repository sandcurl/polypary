use rune::Icon;

macro_rules! pierre {
    ($($name:ident = $file:literal,)*) => {
        $(pub static $name: Icon =
            Icon::svg($file, include_str!(concat!("../../assets/icons/", $file, ".svg")));)*
    };
}

pierre! {
    ARROW_RIGHT = "arrow-right",
    ARROW_UP_RIGHT = "arrow-up-right",
    CHEVRON_DOWN = "chevron-down",
    CLOSE = "x",
    CUBE = "box",
    DOWNLOAD = "download",
    FIT = "arrows-expand",
    FOLDER = "folder-open",
    MINUS = "minus",
    PLUS = "plus",
    RESTART = "reload",
    SIDEBAR = "sidebar-left",
}
