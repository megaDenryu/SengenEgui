//! 論理画素。egui のレイアウト座標の単位であり、表示倍率を掛ける前の寸法である。
//! 物理画素（画面の実際のドット）と混同しないために型で区別する。

/// 論理画素とは、egui のレイアウト座標系で測った長さのことである。
/// 保存の形は、論理画素の数をそのまま書いた数である。
#[derive(
    Clone, Copy, Debug, Default, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
#[repr(transparent)]
pub struct 論理画素(f32);

impl 論理画素 {
    /// 長さ0の論理画素。
    pub const ゼロ: 論理画素 = 論理画素(0.0);

    /// 数値から論理画素を作る。定数の定義でも使えるよう const である。
    pub const fn 生成する(値: f32) -> Self {
        Self(値)
    }

    /// 倍精度の小数（f64）から論理画素を作る。単精度（f32）の最も近い値へ丸める。
    /// 利用する側のドメインが f64 で計算した長さを画面へ渡すときに使う。
    pub fn 倍精度の小数から生成する(値: f64) -> Self {
        Self(super::単精度の小数へ丸める(値))
    }

    /// egui の API へ渡すための生の値。この API 以外で f32 へ戻さない。寸法の計算には `倍精度の小数にする` を使う。
    pub const fn eguiへ渡す値(self) -> f32 {
        self.0
    }

    /// 利用する側のドメインが f64 で寸法を計算するための値。単精度の値をそのまま倍精度へ広げるため、誤差は生じない。
    /// 計算の結果を画面へ戻すときは `倍精度の小数から生成する` を使う。
    pub fn 倍精度の小数にする(self) -> f64 {
        f64::from(self.0)
    }

    /// 向きを捨てた長さ。2つの位置の間の距離を求めるときに使う。
    pub fn 絶対値(self) -> Self {
        Self(self.0.abs())
    }

    // 基準の長さに対するこの長さの比。基準が0なら比が決まらないため None を返す。
    pub(crate) fn 基準で割った比(self, 基準: Self) -> Option<super::次元の無い比> {
        super::次元の無い比::二つの量から求める(
            self.倍精度の小数にする(),
            基準.倍精度の小数にする(),
        )
    }

    // 比を掛けた長さ。単精度の最も近い値へ丸める。
    pub(crate) fn 比を掛ける(self, 比: super::次元の無い比) -> Self {
        Self::倍精度の小数から生成する(
            self.倍精度の小数にする() * 比.倍精度の小数にする(),
        )
    }

    /// 2つの論理画素のうち大きい方を返す。
    pub fn 大きい方(self, 相手: Self) -> Self {
        Self(self.0.max(相手.0))
    }

    /// 2つの論理画素のうち小さい方を返す。
    pub fn 小さい方(self, 相手: Self) -> Self {
        Self(self.0.min(相手.0))
    }

    // 整数の論理画素へ切り上げた長さ。egui が余白を整数へ丸めて使うため、余白を下回らせないときに使う。
    pub(crate) fn 整数へ切り上げる(self) -> Self {
        Self(self.0.ceil())
    }

    // 余白としての、描き手の答えを反映した長さ。答えを整数へ切り上げ、この余白との大きいほうにする。答えが無ければ、この余白のままである。
    // ボタンと入力欄の縦と横の内余白の全部が、描き手の答えを使う規則をこの1か所で通る。
    pub(crate) fn 描き手の答えを反映した余白(self, 答え: Option<Self>) -> Self {
        答え.map_or(self, |答え| self.大きい方(答え.整数へ切り上げる()))
    }
}

/// 論理画素を短く書くための生成の API。`画素(8.0)` のように使う。
pub const fn 画素(値: f32) -> 論理画素 {
    論理画素::生成する(値)
}

impl std::ops::Add for 論理画素 {
    type Output = Self;
    fn add(self, 相手: Self) -> Self {
        Self(self.0 + 相手.0)
    }
}

impl std::ops::Sub for 論理画素 {
    type Output = Self;
    fn sub(self, 相手: Self) -> Self {
        Self(self.0 - 相手.0)
    }
}

impl std::ops::Mul<f32> for 論理画素 {
    type Output = Self;
    fn mul(self, 倍率: f32) -> Self {
        Self(self.0 * 倍率)
    }
}

impl std::fmt::Display for 論理画素 {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(出力, "{}px", self.0)
    }
}
