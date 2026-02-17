/// Messages from Xanadu Core → Platform Renderer
/// "Here's what to show on screen"
#[derive(Debug, Clone)]
pub enum RenderCommand {
    /// Create a new view element
    CreateView {
        id: ViewId,
        kind: ViewKind,
        props: Vec<Property>,
    },

    /// Update a property on existing view
    UpdateView {
        id: ViewId,
        prop: Property,
    },

    /// Remove a view
    DeleteView {
        id: ViewId,
    },

    /// Set the children of a container
    SetChildren {
        parent: ViewId,
        children: Vec<ViewId>,
    },

    /// Replace entire view tree (full re-render)
    ReplaceTree {
        root: ViewNode,
    },

    /// Show text output (for println)
    PrintText {
        text: String,
    },

    /// Platform actions
    SetTitle {
        title: String,
    },
    Navigate {
        route: String,
    },
    ShowDialog {
        title: String,
        message: String,
    },
    Exit {
        code: i32,
    },
}

/// Messages from Platform Renderer → Xanadu Core
/// "Here's what the user did"
#[derive(Debug, Clone)]
pub enum PlatformEvent {
    /// User clicked a view
    Click {
        view_id: ViewId,
    },

    /// User typed text into an input
    TextInput {
        view_id: ViewId,
        text: String,
    },

    /// User changed a value (checkbox, slider, etc.)
    ValueChanged {
        view_id: ViewId,
        value: EventValue,
    },

    /// Key pressed
    KeyPress {
        key: String,
        modifiers: Modifiers,
    },

    /// Window resized
    Resize {
        width: u32,
        height: u32,
    },

    /// Timer tick
    Timer {
        timer_id: u32,
    },

    /// App lifecycle
    Lifecycle(LifecycleEvent),

    /// Custom event from platform
    Custom {
        name: String,
        data: String,
    },
}

/// Unique ID for each view element
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViewId(pub u64);

/// Types of view elements
#[derive(Debug, Clone)]
pub enum ViewKind {
    // Layout
    Column,
    Row,
    Stack,
    ScrollView,
    Center,
    Padding,

    // Content
    Text,
    Image,
    Icon,

    // Interactive
    Button,
    Input,
    Checkbox,
    Slider,
    Toggle,
    Dropdown,

    // Data display
    Table,
    List,
    Card,
    Badge,
    Progress,
    Spinner,
    Divider,

    // Canvas (2D drawing)
    Canvas,
    Circle,
    Rect,
    Line,
    Path,

    // Custom
    Custom(String),
}

/// Properties that can be set on views
#[derive(Debug, Clone)]
pub enum Property {
    // Content
    Text(String),
    Placeholder(String),
    Checked(bool),
    Value(f64),
    Src(String),

    // Layout
    Width(Dimension),
    Height(Dimension),
    Padding(Spacing),
    Margin(Spacing),
    Gap(f64),
    Flex(f64),
    Align(Alignment),
    Justify(Alignment),

    // Style
    BackgroundColor(Color),
    TextColor(Color),
    BorderColor(Color),
    BorderWidth(f64),
    CornerRadius(f64),
    FontSize(f64),
    FontWeight(FontWeight),
    Opacity(f64),

    // Behavior
    OnClick(CallbackId),
    OnInput(CallbackId),
    OnChange(CallbackId),
    Disabled(bool),
    Visible(bool),

    // Canvas
    FillColor(Color),
    StrokeColor(Color),
    StrokeWidth(f64),
    X(f64),
    Y(f64),
    Radius(f64),
}

#[derive(Debug, Clone)]
pub enum Dimension {
    Px(f64),
    Percent(f64),
    Auto,
    Fill,
}

#[derive(Debug, Clone)]
pub struct Spacing {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Spacing {
    pub fn all(v: f64) -> Self {
        Spacing { top: v, right: v, bottom: v, left: v }
    }

    pub fn xy(x: f64, y: f64) -> Self {
        Spacing { top: y, right: x, bottom: y, left: x }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Alignment {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
}

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color { r, g, b, a }
    }

    // Common colors
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    pub const RED: Color = Color::rgb(239, 68, 68);
    pub const GREEN: Color = Color::rgb(34, 197, 94);
    pub const BLUE: Color = Color::rgb(59, 130, 246);
    pub const GRAY: Color = Color::rgb(156, 163, 175);
    pub const YELLOW: Color = Color::rgb(234, 179, 8);
    pub const PURPLE: Color = Color::rgb(168, 85, 247);
    pub const ORANGE: Color = Color::rgb(249, 115, 22);
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);
}

#[derive(Debug, Clone, Copy)]
pub enum FontWeight {
    Normal,
    Bold,
    Light,
}

/// Callback reference for event handlers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CallbackId(pub u64);

/// Values from platform events
#[derive(Debug, Clone)]
pub enum EventValue {
    Text(String),
    Bool(bool),
    Number(f64),
}

/// Keyboard modifiers
#[derive(Debug, Clone, Copy)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

/// App lifecycle events
#[derive(Debug, Clone)]
pub enum LifecycleEvent {
    Mounted,
    Unmounted,
    Paused,
    Resumed,
    BackPressed,
}

/// View node for full tree transfer
#[derive(Debug, Clone)]
pub struct ViewNode {
    pub id: ViewId,
    pub kind: ViewKind,
    pub props: Vec<Property>,
    pub children: Vec<ViewNode>,
}