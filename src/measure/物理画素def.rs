//! 物理画素の長さ。論理画素との換算はウインドウの位置と大きさが受け持つ。

/// 物理画素とは、OS の画面の画素で測った長さまたは座標の成分のことである。
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 物理画素(f32);

impl 物理画素 {
    /// 長さと座標の零。
    pub const ゼロ: Self = Self(0.0);

    /// OS から受け取った画素の数から作る。負の座標も表せる。
    pub const fn from画素(値: f32) -> Self {
        Self(値)
    }

    /// OS との受け渡しの境界で使う画素の数。
    pub const fn osへ渡す値(self) -> f32 {
        self.0
    }

    /// 2つの物理画素のうち小さい方。片方だけが NaN なら、もう片方を返す。
    pub fn 小さい方(self, 相手: Self) -> Self {
        Self(self.0.min(相手.0))
    }

    /// 2つの物理画素のうち大きい方。片方だけが NaN なら、もう片方を返す。
    pub fn 大きい方(self, 相手: Self) -> Self {
        Self(self.0.max(相手.0))
    }
}

impl std::ops::Add for 物理画素 {
    type Output = Self;
    fn add(self, 相手: Self) -> Self {
        Self(self.0 + 相手.0)
    }
}

impl std::ops::Sub for 物理画素 {
    type Output = Self;
    fn sub(self, 相手: Self) -> Self {
        Self(self.0 - 相手.0)
    }
}
