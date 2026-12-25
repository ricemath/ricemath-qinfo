# Methods: complex

The type `Complex<T>` holds `re` and `im` of the float type `T`. Operations are the plain formulas in the order written in `src/complex.rs`.

## Complex::new

**Calculates:** the number `re + i im`. **Equation:** none. **Steps:** the function stores the two parts. **Range and errors:** none; any part is allowed. **Definition:** the constructor of the pair `(re, im)`.

## Complex::real

**Calculates:** the number `re + 0 i`. **Equation:** none. **Steps:** it stores `re` and the zero of `T`. **Range and errors:** none. **Definition:** the real number as a complex number.

## Complex::zero

**Calculates:** the number 0. **Equation:** none. **Steps:** both parts are the zero of `T`. **Range and errors:** none. **Definition:** the additive identity.

## Complex::one

**Calculates:** the number 1. **Equation:** none. **Steps:** `re` is the one of `T`, `im` is the zero. **Range and errors:** none. **Definition:** the multiplicative identity.

## Complex::conj

**Calculates:** the conjugate. **Equation:** `conj(a + i b) = a - i b`. **Steps:** the function keeps `re` and negates `im`. **Range and errors:** none. **Definition:** the complex conjugate.

## Complex::norm_sqr

**Calculates:** the squared modulus. **Equation:** `|z|^2 = re^2 + im^2`. **Steps:** the function squares both parts and adds them; there is no square root. **Range and errors:** none; the result is 0 or more, or not finite if an input part is not finite. **Definition:** the squared modulus.

## Complex::abs

**Calculates:** the modulus. **Equation:** `|z| = sqrt(re^2 + im^2)`. **Steps:** the function calls `hypot` on the two parts, so the squares do not overflow or underflow early. **Range and errors:** none. **Definition:** the modulus of a complex number.

## Complex::scale

**Calculates:** the product with a real number `s`. **Equation:** `s (a + i b) = s a + i s b`. **Steps:** the function multiplies each part by `s`. **Range and errors:** none. **Definition:** the product of a complex number and a real number.

## Complex::is_finite

**Calculates:** a flag: both parts are finite. **Equation:** none. **Steps:** the function tests `re.is_finite()` and `im.is_finite()` and returns the logical and. **Range and errors:** none. **Definition:** a helper test for NaN and infinity.
