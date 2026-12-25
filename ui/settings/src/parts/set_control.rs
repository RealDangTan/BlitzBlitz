//! Từ SetControl.dc.html của bản vẽ.
use crate::prelude::*;

/// Một ô điều khiển ở bên phải một dòng cài đặt.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Ctl {
    /// `switch`, `pick`, `seg`, `keys`, `button`, `state`, `text`, `step`, `more`, `meter`, `hues`.
    #[serde(deserialize_with = "word")]
    pub kind: Word,
    pub label: String,
    /// Tên việc đang chỉnh, cho máy đọc màn hình.
    pub what: String,
    pub on: bool,
    #[serde(deserialize_with = "word")]
    pub look: Word,
    pub icon: String,
    #[serde(deserialize_with = "word")]
    pub hue: Word,
    pub keys: String,
    pub fixed: bool,
    pub listening: bool,
    /// Đang đợi phím thì nhận luôn con trỏ bàn phím.
    #[serde(skip)]
    pub grab: bool,
    pub value: f64,
    pub items: Vec<Choice>,
    #[serde(skip)]
    pub press: On,
    #[serde(skip)]
    pub minus: On,
    #[serde(skip)]
    pub plus: On,
    #[serde(skip)]
    pub on_key: On<ev::KeyboardEvent>,
    #[serde(skip)]
    pub pick: On<&'static str>,
}

/// Một ô của dãy nút chọn một.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Choice {
    pub label: String,
    pub on: bool,
    #[serde(skip)]
    pub press: On,
}

impl Ctl {
    pub fn switch(what: impl Into<String>, on: bool, press: impl Into<On>) -> Ctl {
        Ctl { kind: "switch", what: what.into(), on, press: press.into(), ..Ctl::default() }
    }

    pub fn button(label: impl Into<String>, look: &'static str, icon: impl Into<String>, press: impl Into<On>) -> Ctl {
        Ctl { kind: "button", label: label.into(), look, icon: icon.into(), press: press.into(), ..Ctl::default() }
    }

    pub fn state(label: impl Into<String>, hue: &'static str) -> Ctl {
        Ctl { kind: "state", label: label.into(), hue, ..Ctl::default() }
    }

    pub fn text(label: impl Into<String>) -> Ctl {
        Ctl { kind: "text", label: label.into(), ..Ctl::default() }
    }

    pub fn more(label: impl Into<String>, press: impl Into<On>) -> Ctl {
        Ctl { kind: "more", label: label.into(), press: press.into(), ..Ctl::default() }
    }

    pub fn meter(label: impl Into<String>, value: f64, hue: &'static str) -> Ctl {
        Ctl { kind: "meter", label: label.into(), value, hue, ..Ctl::default() }
    }

    pub fn is_small(&self) -> bool {
        matches!(self.kind, "switch" | "more")
    }

    /// Rộng hết dòng trên điện thoại.
    pub fn is_wide(&self) -> bool {
        matches!(self.kind, "seg" | "meter")
    }
}

#[component]
pub fn SetControl(
    #[prop(into)] it: Signal<Ctl>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let full = calc(move || if phone.get() && it.with(Ctl::is_wide) { "width: 100%" } else { "" });
    let seg = calc(move || !phone.get() && it.with(|c| c.kind == "seg"));
    let seg_wide = calc(move || phone.get() && it.with(|c| c.kind == "seg"));
    let is = move |kind: &'static str| move || it.with(|c| c.kind == kind);
    let (label, what, hue, press) = (sig!(it.label), sig!(it.what), sig!(it.hue), On::from(sig!(it.press)));
    view! {
        <div>
            <div style=css!("display: flex; align-items: center; {}", full)>
                <Show when=is("switch")>
                    <Switch on=sig!(it.on) what=what phone=phone on_press=press />
                </Show>
                <Show when=is("pick")>
                    <PickButton label=label what=what on_press=press />
                </Show>
                <Show when=yes!(seg_wide)>
                    <div style="flex: 1; min-width: 0">
                        <Segmented label=what fill=true>
                            <Each list=sig!(it.items) key=|i, _| i let:s>
                                <div style="flex: 1 1 auto; min-width: 0">
                                    <SegItem icon="" label=sig!(s.label) pad=12.0 fill=true on=sig!(s.on) on_press=sig!(s.press) />
                                </div>
                            </Each>
                        </Segmented>
                    </div>
                </Show>
                <Show when=yes!(seg)>
                    <Segmented label=what>
                        <Each list=sig!(it.items) key=|i, _| i let:s>
                            <SegItem icon="" label=sig!(s.label) on=sig!(s.on) on_press=sig!(s.press) />
                        </Each>
                    </Segmented>
                </Show>
                <Show when=is("keys")>
                    <KeyCombo keys=sig!(it.keys) what=what fixed=sig!(it.fixed) listening=sig!(it.listening) grab=it.with_untracked(|c| c.grab) on_press=press on_key=sig!(it.on_key) />
                </Show>
                <Show when=is("button")>
                    <Button label=label kind=sig!(it.look) icon=sig!(it.icon) on_press=press />
                </Show>
                <Show when=is("state")>
                    <StateTag label=label hue=hue />
                </Show>
                <Show when=is("text")>
                    <span style="font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3); white-space: nowrap">
                        <span>{txt!(label)}</span>
                    </span>
                </Show>
                <Show when=is("step")>
                    <Stepper label=label what=what on_minus=sig!(it.minus) on_plus=sig!(it.plus) />
                </Show>
                <Show when=is("more")>
                    <span style="margin-right: -10px">
                        <IconButton icon="ellipsis" label=label kind="plain" size=44.0 glyph=23.0 w=3.0 on_press=press />
                    </span>
                </Show>
                <Show when=is("meter")>
                    <div style=at!(full)>
                        <Meter value=sig!(it.value) label=label hue=hue fill=phone />
                    </div>
                </Show>
                <Show when=is("hues")>
                    <ColorPick hue=hue phone=phone on_pick=sig!(it.pick) />
                </Show>
            </div>
        </div>
    }
}
