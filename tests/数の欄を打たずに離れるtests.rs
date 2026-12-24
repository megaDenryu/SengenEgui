//! 数の欄とスライダーの数値の欄は、打たずに欄を離れたときは何も知らせず、打った字は今までどおり値にする。

mod common;

use common::image::描画した矩形;
use common::output::入力を指定して描画する;
use sengen_egui::{スタイル, スライダー, ノード, 数値入力, 枠線の色, 色};

/// 欄が2桁や4桁の字で出すと、字を読み直した量が元の量と違う量。
const 元の量: f64 = 0.123_456_789;
const 数値入力の位置: egui::Pos2 = egui::pos2(20.0, 18.0);
const 欄の外の位置: egui::Pos2 = egui::pos2(300.0, 300.0);

type 欄の組み方 = fn() -> ノード<応答>;

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    変えた(f64),
    終えた(f64),
    取りやめた(f64),
}

#[derive(Clone, Copy, Debug)]
enum 離れ方 {
    タブ,
    確定キー,
    欄の外を押す,
}

fn 確定の欄() -> ノード<応答> {
    数値入力(元の量, 0.0..=10.0, 応答::変えた)
        .操作を終えたら発する(応答::終えた)
        .into()
}

fn 打鍵の欄() -> ノード<応答> {
    数値入力(元の量, 0.0..=10.0, 応答::変えた).into()
}

fn 数値の欄の付いたスライダー() -> ノード<応答> {
    スライダー(元の量, 0.0..=1.0, 応答::変えた)
        .幅(sengen_egui::画素(100.0))
        .操作を終えたら発する(応答::終えた)
        .into()
}

/// 欄を押して直接入力にし、egui が欄の字を置くフレームを1つ描いてから、応答を返す。
fn 編集を始める(
    eguiの本体: &egui::Context,
    位置: egui::Pos2,
    木を組む: &dyn Fn() -> ノード<応答>,
) -> Vec<応答> {
    let mut 集まり = common::左クリックする(eguiの本体, 位置, 木を組む);
    集まり.extend(common::描画する(eguiの本体, vec![], 木を組む));
    集まり
}

fn 離れる(
    eguiの本体: &egui::Context,
    方: 離れ方,
    木を組む: &dyn Fn() -> ノード<応答>,
) -> Vec<応答> {
    let 出来事一覧 = match 方 {
        離れ方::タブ => vec![common::キー押下(egui::Key::Tab, egui::Modifiers::NONE)],
        離れ方::確定キー => vec![common::キー押下(
            egui::Key::Enter,
            egui::Modifiers::NONE,
        )],
        離れ方::欄の外を押す => vec![
            egui::Event::PointerMoved(欄の外の位置),
            common::ボタンの出来事(欄の外の位置, egui::PointerButton::Primary, true),
        ],
    };
    let mut 集まり = common::描画する(eguiの本体, 出来事一覧, 木を組む);
    集まり.extend(common::描画する(eguiの本体, vec![], 木を組む));
    集まり
}

#[test]
fn 打たずに欄を離れても何も知らせない() {
    let 欄の一覧: [(&str, 欄の組み方); 2] = [("確定の欄", 確定の欄), ("打鍵の欄", 打鍵の欄)];
    for (名前, 欄) in 欄の一覧 {
        for 方 in [離れ方::タブ, 離れ方::確定キー, 離れ方::欄の外を押す] {
            let eguiの本体 = egui::Context::default();
            let mut 集まり = 編集を始める(&eguiの本体, 数値入力の位置, &欄);
            集まり.extend(離れる(&eguiの本体, 方, &欄));
            assert!(集まり.is_empty(), "{名前} {方:?} {集まり:?}");
        }
    }
}

#[test]
fn タブで入って打たずにタブで出ても何も知らせない() {
    let eguiの本体 = egui::Context::default();
    let mut 集まり = common::描画する(&eguiの本体, vec![], &確定の欄);
    集まり.extend(離れる(&eguiの本体, 離れ方::タブ, &確定の欄));
    集まり.extend(離れる(&eguiの本体, 離れ方::タブ, &確定の欄));
    assert!(集まり.is_empty(), "{集まり:?}");
}

#[test]
fn スライダーの数値の欄を打たずに離れても何も知らせない() {
    for 方 in [離れ方::タブ, 離れ方::確定キー, 離れ方::欄の外を押す] {
        let eguiの本体 = egui::Context::default();
        let 軌道の右端 = 描画した矩形(&eguiの本体, 数値の欄の付いたスライダー()).right();
        let 数値の欄 = egui::pos2(軌道の右端 - 10.0, 18.0);
        let mut 集まり = 編集を始める(&eguiの本体, 数値の欄, &数値の欄の付いたスライダー);
        集まり.extend(離れる(&eguiの本体, 方, &数値の欄の付いたスライダー));
        assert!(集まり.is_empty(), "{方:?} {集まり:?}");
    }
}

#[test]
fn 打ち直して出ていた字と同じにして確定すると打った字の量になる() {
    let eguiの本体 = egui::Context::default();
    let _ = 編集を始める(&eguiの本体, 数値入力の位置, &確定の欄);
    let 全部を選ぶ = common::キー押下(egui::Key::A, egui::Modifiers::COMMAND);
    let _ = common::描画する(&eguiの本体, vec![全部を選ぶ], &確定の欄);
    let _ = common::描画する(&eguiの本体, vec![common::文字入力("0.12")], &確定の欄);
    let 集まり = 離れる(&eguiの本体, 離れ方::確定キー, &確定の欄);
    assert_eq!(集まり, vec![応答::変えた(0.12), 応答::終えた(0.12)]);
}

#[test]
fn 打鍵と確定が同じフレームでも打った字の量になる() {
    let eguiの本体 = egui::Context::default();
    let _ = 編集を始める(&eguiの本体, 数値入力の位置, &確定の欄);
    let 全部を選ぶ = common::キー押下(egui::Key::A, egui::Modifiers::COMMAND);
    let _ = common::描画する(&eguiの本体, vec![全部を選ぶ], &確定の欄);
    let 打って確定 = vec![
        common::文字入力("2.5"),
        common::キー押下(egui::Key::Enter, egui::Modifiers::NONE),
    ];
    let 集まり = common::描画する(&eguiの本体, 打って確定, &確定の欄);
    assert_eq!(集まり, vec![応答::変えた(2.5), 応答::終えた(2.5)]);
}

fn 取りやめられるスライダー() -> ノード<応答> {
    スライダー(元の量, 0.0..=1.0, 応答::変えた)
        .幅(sengen_egui::画素(100.0))
        .操作を終えたら発する(応答::終えた)
        .ドラッグを取りやめたら発する(応答::取りやめた)
        .into()
}

#[test]
fn 数値の欄を開いたまま軌道を引いて取りやめると始める前の量を知らせる() {
    let eguiの本体 = egui::Context::default();
    let 軌道の右端 = 描画した矩形(&eguiの本体, 取りやめられるスライダー()).right();
    let 数値の欄 = egui::pos2(軌道の右端 - 10.0, 18.0);
    let _ = 編集を始める(&eguiの本体, 数値の欄, &取りやめられるスライダー);
    let 押す位置 = egui::pos2(40.0, 18.0);
    let 引く位置 = egui::pos2(80.0, 18.0);
    let mut 集まり = Vec::new();
    for 出来事一覧 in [
        vec![
            egui::Event::PointerMoved(押す位置),
            common::ボタンの出来事(押す位置, egui::PointerButton::Primary, true),
        ],
        vec![egui::Event::PointerMoved(引く位置)],
        vec![common::キー押下(
            egui::Key::Escape,
            egui::Modifiers::NONE,
        )],
        vec![common::ボタンの出来事(
            引く位置,
            egui::PointerButton::Primary,
            false,
        )],
    ] {
        集まり.extend(common::描画する(
            &eguiの本体,
            出来事一覧,
            &取りやめられるスライダー,
        ));
    }
    assert!(集まり.contains(&応答::取りやめた(元の量)), "{集まり:?}");
    assert!(
        !集まり.iter().any(|応答| matches!(応答, 応答::終えた(_))),
        "{集まり:?}"
    );
}

const 打ちかけの色: 色 = 色::RED;

fn 打ちかけを囲む欄() -> ノード<応答> {
    数値入力(元の量, 0.0..=10.0, 応答::変えた)
        .操作を終えたら発する(応答::終えた)
        .打ちかけの間の装飾(スタイル {
            枠線色: Some(枠線の色::指定の色(打ちかけの色)),
            ..スタイル::無指定
        })
        .into()
}

fn 打ちかけの枠を描いたか(出力: &egui::FullOutput) -> bool {
    common::shapes::平らな図形(出力)
        .iter()
        .any(|図形| matches!(図形, egui::Shape::Rect(矩形) if 矩形.stroke.color == 打ちかけの色))
}

#[test]
fn 打った後に別のウインドウへ移って戻っても打った量と打ちかけの枠が残る() {
    let eguiの本体 = egui::Context::default();
    let _ = 編集を始める(&eguiの本体, 数値入力の位置, &打ちかけを囲む欄);
    let 全部を選ぶ = common::キー押下(egui::Key::A, egui::Modifiers::COMMAND);
    let _ = common::描画する(&eguiの本体, vec![全部を選ぶ], &打ちかけを囲む欄);
    let _ = common::描画する(
        &eguiの本体,
        vec![common::文字入力("2.5")],
        &打ちかけを囲む欄,
    );
    let 別のウインドウにいる = egui::RawInput {
        focused: false,
        ..Default::default()
    };
    let _ = 入力を指定して描画する(&eguiの本体, 別のウインドウにいる, &打ちかけを囲む欄);
    let (_, 出力) = 入力を指定して描画する(
        &eguiの本体,
        egui::RawInput::default(),
        &打ちかけを囲む欄,
    );
    assert!(打ちかけの枠を描いたか(&出力));
    let 集まり = 離れる(&eguiの本体, 離れ方::確定キー, &打ちかけを囲む欄);
    assert_eq!(集まり, vec![応答::変えた(2.5), 応答::終えた(2.5)]);
}
