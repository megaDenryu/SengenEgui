//! 見本帳のアイコン。SVG は利用する側のリポジトリに置き、`include_str!` で取り込んで `const` に定義する。
//! 形は自分で描いた単純な線の図であり、Lucide と同じ 24×24 の枠・線の太さ2・丸い端の作りにしている。

use sengen_egui::アイコン;

/// 虫眼鏡。
pub const 検索: アイコン = アイコン::svgの本文から作る(include_str!("icons/search.svg"));

/// 2本のつまみを持つ設定の図。
pub const 設定: アイコン =
    アイコン::svgの本文から作る(include_str!("icons/sliders.svg"));

/// ばつ印。パネルのタブを閉じる印に使う。
pub const 閉じる: アイコン =
    アイコン::svgの本文から作る(include_str!("icons/close.svg"));

/// 十字。パネルのタブを足す印に使う。
pub const 足す: アイコン = アイコン::svgの本文から作る(include_str!("icons/plus.svg"));

/// 横に並んだ3つの点。入りきらないものをまとめたメニューの印に使う。
pub const 三点: アイコン =
    アイコン::svgの本文から作る(include_str!("icons/ellipsis.svg"));
