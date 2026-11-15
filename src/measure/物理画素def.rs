//! 物理画素の長さ。論理画素との換算はウインドウの位置と大きさが受け持つ。

/// 物理画素とは、OS の画面の画素で測った長さまたは座標の成分のことである。
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 物理画素(f32);

impl 物理画素 {
    /// OS から受け取った画素の数から作る。負の座標も表せる。
    pub const fn from画素(値: f32) -> Self {
        Self(値)
    }

    /// OS との受け渡しの境界で使う画素の数。
    pub const fn osへ渡す値(self) -> f32 {
        self.0
    }
}
