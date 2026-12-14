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

