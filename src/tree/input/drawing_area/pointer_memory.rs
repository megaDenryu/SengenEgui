//! 欄のポインタの記憶。二次元の描画の欄が描画をまたいで覚えておく、欄で押しているボタンと、前に知らせた位置と、
//! ダブルクリックを見分けるための前に離した押下である。木は毎フレーム組み直すため、egui の一時記憶へ欄の識別子ごとに置く。
//! 触れるのは、この記憶の3つの項目だけである。押しているボタンは、欄で押してから離すまで（離したことを取りこぼしたら、
//! ボタンが上がっていたと分かった描画まで）の間だけ並びに入る。

use super::event::ポインタのボタン;

/// 前に離した押下とは、ダブルクリックを見分けるために覚えておく、直前に離したボタンと、その時刻と位置の組のことである。
#[derive(Clone, Copy)]
struct 前に離した押下 {
    ボタン: ポインタのボタン,
    時刻: f64,
    位置: egui::Pos2,
}

/// 欄のポインタの記憶とは、二次元の描画の欄が描画をまたいで覚えておくポインタの状態のことである。
#[derive(Clone, Default)]
pub(super) struct 欄のポインタの記憶 {
    押しているボタン: Vec<ポインタのボタン>,
    前に知らせた位置: Option<egui::Pos2>,
    前に離した: Option<前に離した押下>,
}

impl 欄のポインタの記憶 {
    pub(super) fn 一時記憶から読む(ui: &egui::Ui, 識別: egui::Id) -> Self {
        ui.data(|記憶域| 記憶域.get_temp::<Self>(識別))
            .unwrap_or_default()
    }

    pub(super) fn 一時記憶へ置く(self, ui: &egui::Ui, 識別: egui::Id) {
        ui.data_mut(|記憶域| 記憶域.insert_temp(識別, self));
    }

    pub(super) fn 押しているか(&self) -> bool {
        !self.押しているボタン.is_empty()
    }

    /// 押したことを覚え、同じボタンの前に離した押下からダブルクリックとみなせる時間と距離のうちかを返す。
    pub(super) fn 押したことを覚える(
        &mut self,
        ボタン: ポインタのボタン,
        時刻: f64,
        位置: egui::Pos2,
        見分け方: &egui::InputOptions,
    ) -> bool {
        if !self.押しているボタン.contains(&ボタン) {
            self.押しているボタン.push(ボタン);
        }
        self.前に知らせた位置 = Some(位置);
        self.前に離した.is_some_and(|前| {
            前.ボタン == ボタン
                && 時刻 - 前.時刻 <= 見分け方.max_double_click_delay
                && (位置 - 前.位置).length() <= 見分け方.max_click_dist
        })
    }

    /// 離したことを覚える。欄で押していなかったボタンなら何も覚えず false を返す。
    pub(super) fn 離したことを覚える(
        &mut self,
        ボタン: ポインタのボタン,
        時刻: f64,
        位置: egui::Pos2,
    ) -> bool {
        let 離す前の数 = self.押しているボタン.len();
        self.押しているボタン
            .retain(|押している| *押している != ボタン);
        if self.押しているボタン.len() == 離す前の数 {
            return false;
        }
        self.前に離した = Some(前に離した押下 {
            ボタン, 時刻, 位置
        });
        true
    }

    /// 動いた先を覚え、前に知らせた位置からの移動量を返す。前に知らせた位置が無ければ0を返す。
    pub(super) fn 動いた先を覚える(&mut self, 位置: egui::Pos2) -> egui::Vec2 {
        let 移動量 = self
            .前に知らせた位置
            .map_or(egui::Vec2::ZERO, |前| 位置 - 前);
        self.前に知らせた位置 = Some(位置);
        移動量
    }

    /// 欄の外で動いたため、次に欄へ戻ったときに外での移動を移動量へ含めないよう、前に知らせた位置を忘れる。
    pub(super) fn 前に知らせた位置を忘れる(&mut self) {
        self.前に知らせた位置 = None;
    }

    /// 欄で押していたのに、離したことを egui が知らせないまま上がっていたボタン（ウィンドウの外で離した等）を、
    /// 前に知らせた位置で離したことにして覚え、そのボタンと位置の並びを返す。押したままかは渡した判定で決める。
    pub(super) fn 上がっていたボタンを離したことにする(
        &mut self,
        押したままか: impl Fn(ポインタのボタン) -> bool,
        時刻: f64,
    ) -> Vec<(ポインタのボタン, egui::Pos2)> {
        let Some(位置) = self.前に知らせた位置 else {
            return Vec::new();
        };
        let 上がっていた: Vec<ポインタのボタン> = self
            .押しているボタン
            .iter()
            .copied()
            .filter(|ボタン| !押したままか(*ボタン))
            .collect();
        上がっていた
            .into_iter()
            .filter(|ボタン| self.離したことを覚える(*ボタン, 時刻, 位置))
            .map(|ボタン| (ボタン, 位置))
            .collect()
    }
}
