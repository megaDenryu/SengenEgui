//! egui から読む欄のポインタの入力。二次元の描画の欄が1回の描画で egui から読むもの（そのフレームの出来事・時刻・
//! ダブルクリックを見分ける時間と距離・ホイールの量・ポインタの位置・押したままのボタン）を、egui の入力の状態から1回で写し取る。
//! 欄が egui の入力を読むのはこのファイルだけであり、出来事へ直す工程（pointer_input.rs）は写し取った値だけを読む。
//! 押下の修飾キーは押下の出来事が持つ値を読む。描画の時点の入力の状態を読むと、描画が重いときに、押した後で離したキーを取り違える。
//! 出来事は、欄が読む種類（動いた・押した・離した）へ分けて持ち、欄が読まない出来事（キー・文字等）は持たない。
//! ホイールは出来事ごとでなくフレームの合計（egui が論理画素へ直した量）で読む。

use super::event::ポインタのボタン;

/// 欄が読むポインタの入力とは、egui の出来事1つを、二次元の描画の欄が読む種類に分けた値のことである。
#[derive(Clone, Copy)]
pub(super) enum 欄が読むポインタの入力 {
    動いた(egui::Pos2),
    押した(ポインタのボタン, egui::Pos2, egui::Modifiers),
    離した(ポインタのボタン, egui::Pos2),
}

impl 欄が読むポインタの入力 {
    fn eguiの出来事から分ける(出来事: &egui::Event) -> Option<Self> {
        match *出来事 {
            egui::Event::PointerMoved(位置) => Some(Self::動いた(位置)),
            egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers,
            } => {
                let ボタン = ポインタのボタン::eguiのボタンから作る(button);
                Some(if pressed {
                    Self::押した(ボタン, pos, modifiers)
                } else {
                    Self::離した(ボタン, pos)
                })
            }
            _ => None,
        }
    }
}

const 全部のボタン: [ポインタのボタン; 5] = [
    ポインタのボタン::左,
    ポインタのボタン::右,
    ポインタのボタン::中,
    ポインタのボタン::戻る,
    ポインタのボタン::進む,
];

/// フレームのポインタの入力とは、二次元の描画の欄が1回の描画で egui から読むポインタの入力を写し取った値のことである。
pub(super) struct フレームのポインタの入力 {
    pub(super) 出来事の並び: Vec<欄が読むポインタの入力>,
    pub(super) 時刻: f64,
    pub(super) 見分け方: egui::InputOptions,
    pub(super) ホイールの量: egui::Vec2,
    pub(super) ポインタの位置: Option<egui::Pos2>,
    押したままのボタン: Vec<ポインタのボタン>,
}

impl フレームのポインタの入力 {
    pub(super) fn eguiから写し取る(ui: &egui::Ui) -> Self {
        let 見分け方 = ui.ctx().options(|設定| 設定.input_options);
        ui.input(|入力| Self {
            出来事の並び: 入力
                .events
                .iter()
                .filter_map(欄が読むポインタの入力::eguiの出来事から分ける)
                .collect(),
            時刻: 入力.time,
            見分け方,
            ホイールの量: 入力.raw_scroll_delta,
            ポインタの位置: 入力.pointer.latest_pos(),
            押したままのボタン: 全部のボタン
                .into_iter()
                .filter(|ボタン| 入力.pointer.button_down(ボタン.eguiのボタンへ戻す()))
                .collect(),
        })
    }

    /// フレームの終わりにそのボタンを押したままか。
    pub(super) fn 押したままか(&self, ボタン: ポインタのボタン) -> bool {
        self.押したままのボタン.contains(&ボタン)
    }
}
