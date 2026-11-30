//! タブの帯が OS の題の帯を兼ねるときに、帯の右端へ置く最小化・最大化（最大化中は元に戻す）・閉じるのボタン。
//! 押すと、今描いているビューポート（メインのウインドウ）へ OS のウインドウの命令を送る。並べ方は変えない。

use crate::theme::押せる部品の上のカーソル;
use crate::部品の描き手の差し替え::部品の状態;

const 一つのボタンの幅: f32 = 40.0;
/// 3つのボタンが帯の右端で占める幅。
pub(super) const ウインドウのボタンの並びの幅: f32 = 一つのボタンの幅 * 3.0;
const 絵の半分の大きさ: f32 = 4.5;
const 閉じるの上の地の色: egui::Color32 = egui::Color32::from_rgb(232, 17, 35); // Windows の題の帯の閉じるボタンと同じ赤

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ウインドウのボタン {
    最小化,
    最大化と元に戻す,
    閉じる,
}

/// 3つのボタンを矩形の右端から描き、押されたボタンの命令を送る。
pub(super) fn ウインドウのボタンを描く(
    ui: &egui::Ui,
    識別子: egui::Id,
    矩形: egui::Rect,
) {
    let 最大化している = ui
        .ctx()
        .input(|入力| 入力.viewport().maximized)
        .unwrap_or(false);
    let 描き手 = ui.painter().with_clip_rect(矩形.intersect(ui.clip_rect()));
    let 並び = [
        ウインドウのボタン::最小化,
        ウインドウのボタン::最大化と元に戻す,
        ウインドウのボタン::閉じる,
    ];
    for (右からの数, ボタン) in (1_u8..=3).rev().zip(並び) {
        let 左端 = 矩形.right() - 一つのボタンの幅 * f32::from(右からの数);
        let ボタンの矩形 = egui::Rect::from_min_size(
            egui::pos2(左端, 矩形.top()),
            egui::vec2(一つのボタンの幅, 矩形.height()),
        );
        let 反応 = ui.interact(
            ボタンの矩形.intersect(矩形),
            識別子.with(ボタン),
            egui::Sense::click(),
        );
        押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, &反応);
        let 乗っているか = 部品の状態::from反応(&反応, false).乗っているか();
        let 絵の色 = 地と絵の色(ui, &描き手, ボタン, ボタンの矩形, 乗っているか);
        絵を描く(
            &描き手,
            ボタン,
            ボタンの矩形.center(),
            最大化している,
            絵の色,
        );
        if 反応.clicked() {
            ui.ctx().send_viewport_cmd(match ボタン {
                ウインドウのボタン::最小化 => egui::ViewportCommand::Minimized(true),
                ウインドウのボタン::最大化と元に戻す => {
                    egui::ViewportCommand::Maximized(!最大化している)
                }
                ウインドウのボタン::閉じる => egui::ViewportCommand::Close,
            });
        }
    }
}

/// ポインタが乗ったボタンの地を塗り、絵の色を返す。閉じるボタンは赤い地に白い絵にする。
fn 地と絵の色(
    ui: &egui::Ui,
    描き手: &egui::Painter,
    ボタン: ウインドウのボタン,
    ボタンの矩形: egui::Rect,
    乗っている: bool,
) -> egui::Color32 {
    if !乗っている {
        return ui.visuals().text_color();
    }
    match ボタン {
        ウインドウのボタン::閉じる => {
            描き手.rect_filled(ボタンの矩形, 0.0, 閉じるの上の地の色);
            egui::Color32::WHITE
        }
        ウインドウのボタン::最小化 | ウインドウのボタン::最大化と元に戻す =>
        {
            描き手.rect_filled(ボタンの矩形, 0.0, ui.visuals().widgets.hovered.weak_bg_fill);
            ui.visuals().strong_text_color()
        }
    }
}

/// ボタンの絵を線で描く。最大化中の最大化のボタンは、元に戻すことを表す2つ重ねの四角にする。
fn 絵を描く(
    描き手: &egui::Painter,
    ボタン: ウインドウのボタン,
    中心: egui::Pos2,
    最大化している: bool,
    色: egui::Color32,
) {
    let 線 = egui::Stroke::new(1.0, 色);
    let 半分 = 絵の半分の大きさ;
    match ボタン {
        ウインドウのボタン::最小化 => {
            描き手.line_segment(
                [中心 + egui::vec2(-半分, 0.0), 中心 + egui::vec2(半分, 0.0)],
                線,
            );
        }
        ウインドウのボタン::最大化と元に戻す if 最大化している => {
            let 前 = egui::Rect::from_center_size(
                中心 + egui::vec2(-1.5, 1.5),
                egui::vec2(半分 * 1.6, 半分 * 1.6),
            );
            let ずれ = egui::vec2(3.0, -3.0);
            描き手.rect_stroke(前, 0.0, 線, egui::StrokeKind::Middle);
            描き手.line_segment([前.left_top() + ずれ, 前.right_top() + ずれ], 線);
            描き手.line_segment([前.right_top() + ずれ, 前.right_bottom() + ずれ], 線);
        }
        ウインドウのボタン::最大化と元に戻す => {
            let 四角 = egui::Rect::from_center_size(中心, egui::vec2(半分 * 2.0, 半分 * 2.0));
            描き手.rect_stroke(四角, 0.0, 線, egui::StrokeKind::Middle);
        }
        ウインドウのボタン::閉じる => {
            描き手.line_segment(
                [
                    中心 + egui::vec2(-半分, -半分),
                    中心 + egui::vec2(半分, 半分),
                ],
                線,
            );
            描き手.line_segment(
                [
                    中心 + egui::vec2(-半分, 半分),
                    中心 + egui::vec2(半分, -半分),
                ],
                線,
            );
        }
    }
}
