use std::ops{Add, Sub, Mul, Neg};

// =====================
// LAYER 1: Vector Space (finite or infinite dimension)
// This is the "linear vector space" the paper mentions first.
// =====================

pub trait VectorSpace:
    Sized
    + Clone
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<f64, Output = Self> // salar multiplication (real case for simiplicity)
{
    fn zero() -> Self;
}

// ======================
// LAYER 2: Inner Product Space (Definition 2.1)
// Adds a bilinear form <.,.> with conjugate symmetry
// For real scalars, conjugate = identity, so symmetry suffices.
// =======================
pub trait InnerProductSpace: VectorSpace {
    fn inner(&self, other: &Self) -> f64;

    // Norm induced by inner product: ||x|| = sqrt(<x,x>)
    // Theorem 2.2 says this is automatically a norm
    fn norm(&self) -> f64 {
        self.inner(self).sqrt()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cn(pub Vec<f64>); // using f64 for real case

impl VectorSpace for Cn {
    fn zero() -> Self { Cn(vec![]) }
}

impl Add for Cn {
    type Output = Cn;
    fn add(self, o: Cn) -> Cn {
        Cn(self.0.iter().zip(o.0.iter()).map(|(a,b)| a+b).collect())
    }
}

impl Sub for Cn {
    type Output = Cn;
    fn sub(self, o: Cn) -> {
        Cn(self.o.iter().zip(o.0.iter()).map(|(a,b)|).collect())
    }
}

impl Neg for Cn {
    type Output = Cn;
    fn neg(self) -> Cn { Cn(self.0.iter().map(|a| -a).collect()) }
}

impl Mul<f64> for Cn {
    type Output = Cn;
    fn mul(self, s: f64) -> Cn { Cn(self.0.iter().map(|a| a*s).collect()) }
}

impl InnerProductSpace for Cn {
    fn inner(&self, other: &Self) -> f64 {
        // <x,y> = sum x_k * cong(y_k); for real, conj is identity
        self.0.iter().zip(other.0.iter()).map(|(a,b)| a*b).sum()
    }
}

// example 2.2
#[derive(Clone, Debug)]
pub struct L2Seq(pub Vec<f64>);

impl InnerProductSpace for L2Seq {
    fn inner(&self, other: &Self) -> f64 {
        self.0.iter().zip(other.0.iter()).map(|(a,b)| a*b).sum()
    }
    // For a true l^2 space we'd also need to enforce sum of squares is finite;
    // // here we assume the Vec is finite so it's trivially in l^2.
    // In a real implementation we'd want `Vec<f64>` sized lazily / a closure.
    // 
}

// example 2.3
pub struct ContinuousFn {
    pub f: Box<dyn Fn(f64) -> f64,
    pub a: f64,
    pub b: f64,
}

impl InnerProductSpace for ContinuousFn {
    fn inner(&self, other: &Self) -> f64 {
        // Numerical integration (Simpson's rule)
        let n = 10_000;
        let h = (self.b - self.a) / n as f64;
        let mut acc = 0.0;
        for i in 0..=n {
            let x = self.a + i as f64 * h;
            let w = if i ==0 || i == n { 1.0 }
                    else i % 2 == 0 { 2.0 }
                    else { 4.0 };
            acc += w * (self.f)(x) * (other.f)(x);
        }
        acc * h / 3.0
    }
}
