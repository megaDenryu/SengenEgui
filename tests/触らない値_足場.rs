//! 足場: 触っていない値を、数の欄とスライダーが変えないことを見る。使い終えたら消す。

mod common;

use sengen_egui::{スライダー, ノード, 数値入力};

type 応答 = (&'static str, f32);

fn 欄(値: f32) -> impl Fn() -> ノード<応答> {
    move || {
        数値入力(値, -2000.0..=2000.0, |値| ("変", 値))
            .刻み(0.5)
            .操作を終えたら発する(|値| ("終", 値))
            .into()
    }
}

fn つまみ(値: f32) -> impl Fn() -> ノード<応答> {
    move || {
        スライダー(値, 2.0..=15.0, |値| ("変", 値))
            .刻み(0.5)
            .操作を終えたら発する(|値| ("終", 値))
            .into()
    }
}

fn 触らない(木: &dyn Fn() -> ノード<応答>) -> Vec<応答> {
    let 本体 = egui::Context::default();
    (0..3).flat_map(|_| common::描画する(&本体, vec![], &木)).collect()
}

#[test]
fn 触らない値は変わらない() {
    let mut 出た = Vec::new();
    for 値 in [2500.0, -2500.0, 3.3, 2000.0] {
        出た.push(("欄", 値, 触らない(&欄(値))));
    }
    for 値 in [3.3, 1.0, 20.0, 5.5] {
        出た.push(("つまみ", 値, 触らない(&つまみ(値))));
    }
    assert!(出た.iter().all(|(_, _, 応答)| 応答.is_empty()), "{出た:?}");
}

#[test]
fn 触った値は範囲と刻みに乗る() {
    let 矢印 = |木: &dyn Fn() -> ノード<応答>, キー| {
        let 本体 = egui::Context::default();
        let _ = common::描画する(&本体, vec![], &木);
        let _ = common::描画する(&本体, vec![common::キー押下(egui::Key::Tab, egui::Modifiers::NONE)], &木);
        common::描画する(&本体, vec![common::キー押下(キー, egui::Modifiers::NONE)], &木)
    };
    let 出た = [
        矢印(&欄(2000.0), egui::Key::ArrowUp),
        矢印(&欄(2500.0), egui::Key::ArrowUp),
        矢印(&欄(1999.8), egui::Key::ArrowUp),
        矢印(&つまみ(3.3), egui::Key::ArrowRight),
        矢印(&つまみ(20.0), egui::Key::ArrowRight),
    ];
    let 期待 = [
        vec![],
        vec![("変", 2000.0), ("終", 2000.0)],
        vec![("変", 2000.0), ("終", 2000.0)],
        vec![("変", 4.0), ("終", 4.0)],
        vec![("変", 15.0), ("終", 15.0)],
    ];
    assert_eq!(出た, 期待);
}

#[test]
fn 引いた値は範囲へ収まる() {
    let 引く = |木: &dyn Fn() -> ノード<応答>, 位置: egui::Pos2, 量: f32| {
        common::drag::左ドラッグする(&egui::Context::default(), 位置, 位置 + egui::vec2(量, 0.0), &木)
    };
    let 欄を引いた = 引く(&欄(2500.0), egui::pos2(20.0, 18.0), 60.0);
    let 変: Vec<f32> = 欄を引いた.iter().filter(|(種類, _)| *種類 == "変").map(|(_, 値)| *値).collect();
    assert!(!変.is_empty() && 変.iter().all(|値| *値 == 2000.0), "{欄を引いた:?}");
    let つまみを引いた = 引く(&つまみ(3.3), egui::pos2(20.0, 18.0), 30.0);
    assert!(つまみを引いた.iter().all(|(_, 値)| (値 * 2.0).fract() == 0.0 && (2.0..=15.0).contains(値)), "{つまみを引いた:?}");
    assert!(!つまみを引いた.is_empty());
}

fn 描いた字(本体: &egui::Context, 出来事: Vec<egui::Event>, 木: &dyn Fn() -> ノード<応答>) -> String {
    let 入力 = egui::RawInput { events: 出来事, ..Default::default() };
    let 出力 = 本体.run(入力, |本体| {
        egui::CentralPanel::default().show(本体, |ui| {
            let _ = 木().描画して集める(ui);
        });
    });
    出力.shapes.iter().filter_map(|図形| match &図形.shape {
        egui::Shape::Text(字) => Some(字.galley.text().to_string()),
        _ => None,
    }).collect::<Vec<_>>().join("|")
}

#[test]
fn 端で矢印を押しても字は値と同じ() {
    let 本体 = egui::Context::default();
    let 木 = 欄(2000.0);
    let 初め = 描いた字(&本体, vec![], &木);
    let _ = 描いた字(&本体, vec![common::キー押下(egui::Key::Tab, egui::Modifiers::NONE)], &木);
    let _ = 描いた字(&本体, vec![common::キー押下(egui::Key::ArrowUp, egui::Modifiers::NONE)], &木);
    assert_eq!(描いた字(&本体, vec![], &木), 初め);
}

#[test]
fn 数でない値と長押しは何も出さない() {
    assert_eq!(触らない(&欄(f32::NAN)), vec![]);
    let 長押し = |値: f32| {
        let 本体 = egui::Context::default();
        let 木 = 欄(値);
        let 位置 = egui::pos2(20.0, 18.0);
        let _ = common::描画する(&本体, vec![egui::Event::PointerMoved(位置)], &木);
        let ボタン = |pressed| egui::Event::PointerButton { pos: 位置, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let mut 出た = common::描画する(&本体, vec![ボタン(true)], &木);
        for _ in 0..120 { 出た.extend(common::描画する(&本体, vec![], &木)); }
        出た.extend(common::描画する(&本体, vec![ボタン(false)], &木));
        出た
    };
    assert_eq!(長押し(2500.0), vec![]);
}

#[test]
fn 外から引いてもすぐ中へ動く() {
    let 今 = std::cell::Cell::new(2500.0_f32);
    let 本体 = egui::Context::default();
    let 位置 = egui::pos2(20.0, 18.0);
    let ボタン = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let 回す = |出来事| {
        for (_, 値) in common::描画する(&本体, vec![出来事], &|| 欄(今.get())()) { 今.set(値); }
    };
    回す(egui::Event::PointerMoved(位置));
    回す(ボタン(位置, true));
    for 量 in [10.0, 20.0, 30.0, 40.0] { 回す(egui::Event::PointerMoved(位置 - egui::vec2(量, 0.0))); }
    回す(ボタン(位置 - egui::vec2(40.0, 0.0), false));
    assert!(今.get() < 1995.0 && 今.get() > 1900.0, "{}", 今.get());
}

#[test]
fn 端に着いて離れても丸めた字は値にならない() {
    let 今 = std::cell::Cell::new(3.0_f32);
    let 端 = std::f32::consts::PI;
    let 木 = || 数値入力(今.get(), 0.0..=端, |値| ("変", 値)).操作を終えたら発する(|値| ("終", 値)).into();
    let 本体 = egui::Context::default();
    let 押す = |キー, 修飾| {
        let 出た: Vec<応答> = common::描画する(&本体, vec![common::キー押下(キー, 修飾)], &木);
        for (_, 値) in &出た { 今.set(*値); }
        出た.extend_from(common::描画する(&本体, vec![], &木))
    };
    let _ = common::描画する(&本体, vec![], &木);
    let 無し = egui::Modifiers::NONE;
    押す(egui::Key::Tab, 無し);
    assert_eq!(押す(egui::Key::ArrowUp, 無し), vec![("変", 端), ("終", 端)]);
    assert_eq!(押す(egui::Key::ArrowUp, 無し), vec![]);
    assert_eq!(押す(egui::Key::Enter, 無し), vec![]);
}

#[test]
fn 修飾キーつきの矢印は打ちかけの字を消さない() {
    let 本体 = egui::Context::default();
    let 木 = 欄(5.0);
    let _ = 描いた字(&本体, vec![], &木);
    let _ = 描いた字(&本体, vec![common::キー押下(egui::Key::Tab, egui::Modifiers::NONE)], &木);
    let _ = 描いた字(&本体, vec![common::文字入力("4")], &木);
    let 前 = 描いた字(&本体, vec![common::文字入力("2")], &木);
    let _ = 描いた字(&本体, vec![common::キー押下(egui::Key::ArrowUp, egui::Modifiers::COMMAND)], &木);
    assert_eq!(描いた字(&本体, vec![], &木), 前);
    assert!(前.contains("42"), "{前}");
}

trait 続ける { fn extend_from(self, 後: Self) -> Self; }
impl 続ける for Vec<応答> { fn extend_from(mut self, 後: Self) -> Self { self.extend(後); self } }
