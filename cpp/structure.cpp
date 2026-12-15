#include<iostream>

// ------------------------------------------
// LAYER 1: Vector Space "linear vector space"
// ------------------------------------------
template <typename V>
class VectorSpace {
public:
    virtual V operator+(const V&) const 0;
    virtual V operator-(const V&) const 0;
    virtual V operator*(double) const = 0;
    virtual V operator-() const = 0;
    virtual V zero() const = 0;
    virtual ~VectorSpace() = default;
};

// --------------------------------------------
// LAYER 2: Inner Product Space (Definition 2.2)
// --------------------------------------------
template <typename V>
class InnerProductSpace : public VectorSpace<V> {
public:
    virtual double inner(const V&) const = 0; // (self, other)
    
    // Theorem 2.2
    double norm() const { return std::sqrt(inner(static_cast<const V&>(*this))); }
};
