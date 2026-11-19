//! 見本帳の応答。画面の操作が発する語彙であり、状態（state.rs）が描画の後にまとめて適用する。

use sengen_egui::{範囲枠の操作, 色, 見えている行の範囲};

use crate::sample_player::再生画面の応答;
use crate::sample_range_frames::見本の複数の範囲枠の応答;
use crate::sample_time_rows::見本の時間の行の並びの応答;

/// 応答とは、見本帳の画面の操作の語彙のことである。
#[derive(Clone, Debug)]
pub enum 応答 {
    タブを選んだ(usize),
    押した(&'static str),
    有効を切り替えた(bool),
    一行を変えた(String),
    合言葉を変えた(String),
    複数行を変えた(String),
    数を変えた(i32),
    小数を変えた(f32),
    選んだ(&'static str),
    色を変えた(色),
    ウィンドウを開閉した(bool),
    覆いを開閉した(bool),
    浮き窓を開閉した(bool),
    受け取った(String),
    記録を消した,
    記録の見えている行(見えている行の範囲),
    範囲枠を操作した(範囲枠の操作),
    複数の範囲枠(見本の複数の範囲枠の応答),
    画像をずらした,
    再生画面(再生画面の応答),
    時間の行の並び(見本の時間の行の並びの応答),
}
