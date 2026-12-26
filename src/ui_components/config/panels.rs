use leptos::prelude::*;

use crate::app::commands::{self, HistoryTarget};
use crate::app::ApplicationContext;
use crate::i18n::t;
use crate::core::style::{EditKind, FillPattern, StyleProp};
use crate::ui_components::fields::{
    ActionButton, ColorField, DashField, PatternField, SelColor, SelDashField, SelFillToggle, SelPatternField,
    SelSlider, SelSwatches, SliderField, Swatches, ToggleField,
};

#[derive(Clone, Copy)]
pub struct PanelDefinition {
    pub title: &'static str,
    pub body: fn() -> AnyView,
    pub tools: Option<&'static [&'static str]>,
    pub when: Option<fn(&ApplicationContext) -> bool>,
    pub open: bool,
}

impl PanelDefinition {
    pub fn new(title: &'static str, body: fn() -> AnyView) -> Self {
        PanelDefinition { title, body, tools: None, when: None, open: true }
    }

    pub fn for_tools(mut self, tools: &'static [&'static str]) -> Self {
        self.tools = Some(tools);
        self
    }

    pub fn when(mut self, condition: fn(&ApplicationContext) -> bool) -> Self {
        self.when = Some(condition);
        self
    }

    pub fn collapsed(mut self) -> Self {
        self.open = false;
        self
    }

    pub fn applies(&self, tool_id: &str, app: &ApplicationContext) -> bool {
        self.tools.map_or(true, |list| list.iter().any(|t| *t == tool_id))
            && self.when.map_or(true, |condition| condition(app))
    }
}

const SHAPE_TOOLS: &[&str] = &["line", "arrow", "dimension", "rectangle", "ellipse", "diamond"];
const FILLABLE_TOOLS: &[&str] = &["rectangle", "ellipse", "diamond", "bucket"];

fn has_selection(app: &ApplicationContext) -> bool {
    app.state.selection.get().count > 0
}

fn selection_has_fill(app: &ApplicationContext) -> bool {
    app.state.selection.get().caps.fill
}

pub fn inspector_panels() -> Vec<PanelDefinition> {
    vec![
        PanelDefinition::new("Selection", selection_panel)
            .for_tools(&["select"])
            .when(has_selection),
        PanelDefinition::new("Selection fill", selection_fill_panel)
            .for_tools(&["select"])
            .when(selection_has_fill),
        PanelDefinition::new("Arrange", arrange_panel)
            .for_tools(&["select"])
            .when(has_selection),
        PanelDefinition::new("Marker", marker_panel).for_tools(&["marker"]),
        PanelDefinition::new("Highlighter", highlighter_panel).for_tools(&["highlighter"]),
        PanelDefinition::new("Shape stroke", shape_stroke_panel).for_tools(SHAPE_TOOLS),
        PanelDefinition::new("Shape fill", shape_fill_panel).for_tools(FILLABLE_TOOLS),
        PanelDefinition::new("Corners", corners_panel).for_tools(&["rectangle"]),
        PanelDefinition::new("Eraser", eraser_panel).for_tools(&["eraser"]),
        PanelDefinition::new("Board", board_panel),
        PanelDefinition::new("Macros", macros_panel).collapsed(),
        PanelDefinition::new("History", history_panel),
    ]
}

fn selection_panel() -> AnyView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    view! {
        <div class="panel-note">
            {move || crate::i18n::t_plural("{n} objects selected", state.selection.get().count)}
        </div>
        <SelColor label="Color" target=StyleProp::Color/>
        <SelSwatches target=StyleProp::Color/>
        <SelSlider label="Width" target=StyleProp::Width min=1.0 max=64.0 unit=" px"/>
        <SelSlider label="Opacity" target=StyleProp::Opacity min=5.0 max=100.0 unit="%"/>
        <div hidden=move || !state.selection.get().caps.dash>
            <SelDashField label="Style"/>
        </div>
        <div hidden=move || !state.selection.get().caps.corners>
            <SelSlider label="Corners" target=StyleProp::Corner min=0.0 max=100.0 unit=" px"/>
        </div>
        <div hidden=move || state.selection.get().caps.edit == EditKind::None>
            <button class="action-btn" on:click=move |_| commands::edit_selected(&app)>
                {move || match state.selection.get().caps.edit {
                    EditKind::Polygon => t("Edit polygon…"),
                    EditKind::Solid => t("Edit 3D shape…"),
                    EditKind::Graph => t("Edit graph…"),
                    EditKind::Text => t("Edit text…"),
                    EditKind::None => String::new(),
                }}
            </button>
        </div>
    }
    .into_any()
}

fn selection_fill_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <SelFillToggle label="Fill"/>
        <div class="panel-stack" hidden=move || state.selection.get().style.fill.is_none()>
            <SelColor label="Color" target=StyleProp::Fill/>
            <SelSwatches target=StyleProp::Fill/>
            <SelPatternField label="Pattern"/>
            <div hidden=move || state.selection.get().style.fill_pattern == FillPattern::Solid>
                <SelSlider label="Hatch gap" target=StyleProp::HatchGap min=3.0 max=40.0 unit=" px"/>
            </div>
        </div>
    }
    .into_any()
}

fn arrange_panel() -> AnyView {
    view! {
        <div class="button-row">
            <ActionButton label="Rotate ⟲ 90°" run=commands::rotate_ccw_90/>
            <ActionButton label="Rotate ⟳ 90°" run=commands::rotate_cw_90/>
        </div>
        <div class="button-row">
            <ActionButton label="To front" run=commands::bring_to_front/>
            <ActionButton label="To back" run=commands::send_to_back/>
        </div>
        <div class="button-row">
            <ActionButton label="Duplicate" run=commands::duplicate/>
            <ActionButton label="Delete" run=commands::delete_selection/>
        </div>
    }
    .into_any()
}

fn marker_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <ColorField label="Color" value=state.stroke_color/>
        <Swatches value=state.stroke_color/>
        <SliderField label="Width" value=state.stroke_width min=1.0 max=64.0 unit=" px"/>
        <SliderField label="Opacity" value=state.opacity min=5.0 max=100.0 unit="%"/>
    }
    .into_any()
}

fn shape_stroke_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <ColorField label="Color" value=state.shape_stroke_color/>
        <Swatches value=state.shape_stroke_color/>
        <SliderField label="Width" value=state.shape_stroke_width min=1.0 max=32.0 unit=" px"/>
        <SliderField label="Opacity" value=state.opacity min=5.0 max=100.0 unit="%"/>
        <DashField label="Style" value=state.shape_dash/>
    }
    .into_any()
}

fn shape_fill_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <ToggleField label="Fill shape" value=state.fill_enabled/>
        <ColorField label="Color" value=state.fill_color/>
        <Swatches value=state.fill_color/>
        <PatternField label="Pattern" value=state.fill_pattern/>
        <div hidden=move || state.fill_pattern.get() == FillPattern::Solid>
            <SliderField label="Hatch gap" value=state.hatch_gap min=3.0 max=40.0 unit=" px"/>
        </div>
    }
    .into_any()
}

fn corners_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <SliderField label="Radius" value=state.corner_radius min=0.0 max=100.0 unit=" px"/>
    }
    .into_any()
}

fn eraser_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <SliderField label="Size" value=state.eraser_size min=4.0 max=120.0 unit=" px"/>
    }
    .into_any()
}

fn board_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <ToggleField label="Show grid" value=state.show_grid/>
        <ToggleField label="Snap to grid" value=state.snap_to_grid/>
    }
    .into_any()
}

fn history_panel() -> AnyView {
    view! { <HistoryList/> }.into_any()
}

#[component]
fn HistoryList() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    view! {
        <div class="history">
            {move || {
                let history = state.history.get();
                let mut rows: Vec<AnyView> = Vec::new();

                for (i, label) in history.redo.iter().enumerate().rev() {
                    let target = HistoryTarget::Redo(i + 1);
                    let label = label.clone();
                    rows.push(
                        view! {
                            <button class="history-row future" on:click=move |_| commands::jump_history(&app, target)>
                                {t(&label)}
                            </button>
                        }
                        .into_any(),
                    );
                }
                for (i, label) in history.undo.iter().enumerate() {
                    let target = HistoryTarget::Undo(i);
                    let label = label.clone();
                    let current = i == 0;
                    rows.push(
                        view! {
                            <button
                                class="history-row"
                                class:current=move || current
                                on:click=move |_| commands::jump_history(&app, target)
                            >
                                {t(&label)}
                            </button>
                        }
                        .into_any(),
                    );
                }
                let at_start = history.undo_total == 0;
                let steps_back = history.undo_total;
                rows.push(
                    view! {
                        <button
                            class="history-row start"
                            class:current=move || at_start
                            on:click=move |_| commands::jump_history(&app, HistoryTarget::Undo(steps_back))
                        >
                            {t("Start")}
                        </button>
                    }
                    .into_any(),
                );
                rows.into_iter().collect_view()
            }}
        </div>
    }
}

fn macros_panel() -> AnyView {
    view! { <MacroList/> }.into_any()
}

#[component]
fn MacroList() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    let rows = (0..crate::core::style::MACRO_SLOTS)
        .map(|slot| {
            let key = if slot == 9 { 0 } else { slot + 1 };
            let info = move || state.macros.get().get(slot).cloned().unwrap_or_default();
            view! {
                <div class="macro-row">
                    <kbd class="macro-key">{key}</kbd>
                    <input
                        class="poly-label-input"
                        type="text"
                        maxlength="24"
                        placeholder=format!("{} {}", t("Macro"), key)
                        prop:value=move || info().name
                        disabled=move || info().count == 0
                        on:change:target=move |ev| commands::rename_macro(&app, slot, &ev.target().value())
                    />
                    <span class="macro-count">{move || if info().count == 0 { t("Empty") } else { info().count.to_string() }}</span>
                    <button
                        class="macro-btn"
                        title=t("Store the selection in this slot")
                        disabled=move || state.selection.get().count == 0
                        on:click=move |_| commands::save_macro(&app, slot)
                    >
                        {t("Save")}
                    </button>
                    <button
                        class="macro-btn"
                        title=t("Place a copy in the middle of the view")
                        disabled=move || info().count == 0
                        on:click=move |_| commands::paste_macro_at_center(&app, slot)
                    >
                        {t("Paste")}
                    </button>
                    <button
                        class="macro-btn"
                        title=t("Empty this slot")
                        disabled=move || info().count == 0
                        on:click=move |_| commands::delete_macro(&app, slot)
                    >
                        "×"
                    </button>
                </div>
            }
        })
        .collect_view();

    view! {
        <p class="panel-note">
            {t("Select objects and press Ctrl+Shift+1…9 (or Save) to store them. Press 1…9 to paste a copy at the pointer.")}
        </p>
        <div class="macro-list">{rows}</div>
    }
}

fn highlighter_panel() -> AnyView {
    let state = expect_context::<ApplicationContext>().state;
    view! {
        <ColorField label="Color" value=state.hl_color/>
        <Swatches value=state.hl_color/>
        <SliderField label="Width" value=state.hl_width min=6.0 max=60.0 unit=" px"/>
        <SliderField label="Opacity" value=state.hl_opacity min=10.0 max=80.0 unit="%"/>
    }
    .into_any()
}
