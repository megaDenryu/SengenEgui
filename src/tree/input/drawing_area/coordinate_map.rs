//! 欄の座標の写し。1回の描画で、図の点を egui の画面の位置へ写し（図形を描くとき）、egui の画面の位置を欄の上の位置へ写す
//! （ポインタの入力を知らせるとき）。両方向とも、その描画の視点と欄の左上だけから決まる。

use super::event::欄の上の位置;
use super::figure_point::図の点;
use super::figure_scale::図の単位あたりの論理画素;
use super::view::二次元の視点;
use crate::measure::縦横の論理画素;

/// 欄の座標の写しとは、1回の描画で図の座標と egui の画面の座標を行き来するための、視点と欄の左上の組のことである。
pub(crate) struct 欄の座標の写し {
    視点: 二次元の視点,
    欄の左上: egui::Pos2,
}

impl 欄の座標の写し {
    pub(super) fn 生成する(視点: 二次元の視点, 欄の左上: egui::Pos2) -> Self {
        Self {
            視点, 欄の左上
        }
    }

    pub(super) fn 倍率(&self) -> 図の単位あたりの論理画素 {
        self.視点.倍率()
    }

    pub(super) fn 原点の画面の位置(&self) -> egui::Pos2 {
        self.図の点を画面の位置へ写す(図の点::生成する(0.0, 0.0))
    }

    /// 図の点を egui の画面の位置へ写す。
    pub(crate) fn 図の点を画面の位置へ写す(&self, 点: 図の点) -> egui::Pos2 {
        self.欄の左上 + self.視点.図の点を欄の点へ写す(点).eguiへ渡す値()
    }

    /// egui の画面の位置を、欄の点とその視点で写した図の点の組へ写す。
    pub(super) fn 画面の位置を欄の上の位置へ写す(
        &self,
        位置: egui::Pos2,
    ) -> 欄の上の位置 {
        let 欄の点 = 縦横の論理画素::eguiの大きさから作る(位置 - self.欄の左上);
        欄の上の位置::生成する(欄の点, self.視点.欄の点を図の点へ写す(欄の点))
    }
}
