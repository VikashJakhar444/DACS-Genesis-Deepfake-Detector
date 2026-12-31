// =================================================================
//  DACS GENESIS: MODULE 8 - TENSOR MATHEMATICS
// =================================================================
//  Version: 1.0.0
//  Purpose: N-Dimensional Data Representation and Deep Learning Primitives.
//  Target: Zero-Dependency. Pure Rust f64. Survivable.
// =================================================================

// No imports required — pure Rust std only.

/// A generalized N-Dimensional array for zero-dependency mathematical analysis.
/// Used for spatial image processing, convolutions, and verifying AI latent spaces.
#[derive(Clone, Debug, PartialEq)]
pub struct Tensor {
    shape: Vec<usize>,
    data: Vec<f64>,
}

impl Tensor {
    // --- CONSTRUCTORS ---

    /// Creates a new Tensor with the given shape and flat data.
    /// Returns None if the data length doesn't match the shape's total capacity.
    pub fn new(shape: Vec<usize>, data: Vec<f64>) -> Option<Self> {
        // OMEGA PATCH 5.0: Empty shape guard.
        // product() of an empty iterator = 1, which would accept a 1-element data vec
        // and create a malformed Tensor that panics on any index access.
        if shape.is_empty() { return None; }
        let expected_len: usize = shape.iter().product();
        if data.len() == expected_len {
            Some(Self { shape, data })
        } else {
            None
        }
    }

    /// Creates a new Tensor filled with zeros.
    pub fn zeros(shape: Vec<usize>) -> Self {
        let len: usize = shape.iter().product();
        Self {
            shape,
            data: vec![0.0; len],
        }
    }

    /// Creates a new Tensor filled with ones.
    pub fn ones(shape: Vec<usize>) -> Self {
        let len: usize = shape.iter().product();
        Self {
            shape,
            data: vec![1.0; len],
        }
    }

    // --- ACCESSORS ---

    /// Returns the shape of the tensor.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Calculates the flat index for a given multi-dimensional index.
    #[inline]
    fn calculate_index(&self, indices: &[usize]) -> Option<usize> {
        if indices.len() != self.shape.len() {
            return None;
        }
        let mut flat_index = 0;
        let mut multiplier = 1;
        
        // Iterate backwards through spatial dimensions
        for i in (0..self.shape.len()).rev() {
            if indices[i] >= self.shape[i] {
                return None; // Out of bounds
            }
            flat_index += indices[i] * multiplier;
            multiplier *= self.shape[i];
        }
        Some(flat_index)
    }

    /// Gets a value at the specified N-dimensional index.
    pub fn get(&self, indices: &[usize]) -> Option<f64> {
        self.calculate_index(indices).map(|idx| self.data[idx])
    }

    /// Sets a value at the specified N-dimensional index.
    pub fn set(&mut self, indices: &[usize], val: f64) -> Result<(), &'static str> {
        if let Some(idx) = self.calculate_index(indices) {
            self.data[idx] = val;
            Ok(())
        } else {
            Err("Index out of bounds or shape mismatch")
        }
    }

    // --- MATRIX ALGEBRA (2D) ---

    /// Performs zero-dependency Matrix Multiplication (Dot Product).
    /// Requires this tensor to be (M x K) and the other to be (K x N).
    /// Returns a new Tensor of shape (M x N).
    pub fn matmul(&self, other: &Self) -> Option<Self> {
        if self.shape.len() != 2 || other.shape.len() != 2 {
            return None; // Must be exactly 2D matrices
        }

        let m = self.shape[0];
        let k = self.shape[1];
        let k2 = other.shape[0];
        let n = other.shape[1];

        if k != k2 {
            return None; // Inner dimensions must match
        }

        let mut result = Self::zeros(vec![m, n]);

        // Naive O(N^3) Matrix Multiplication, but pure and invariant.
        for i in 0..m {
            for j in 0..n {
                let mut sum = 0.0;
                for p in 0..k {
                    let a_val = self.data[i * k + p];
                    let b_val = other.data[p * n + j];
                    sum += a_val * b_val;
                }
                result.data[i * n + j] = sum;
            }
        }
        Some(result)
    }

    // --- SPATIAL FILTERS (2D Image Processing) ---

    /// Applies a 2D convolution over a 2D Tensor (Image).
    /// Used natively by DACS to extract high-frequency noise gradients (Sobel/Scharr) 
    /// without relying on OpenCV or other external libraries.
    /// Deepfake Usage: Finding boundary anomalies and compression block-edges.
    pub fn conv2d(&self, kernel: &Self) -> Option<Self> {
        if self.shape.len() != 2 || kernel.shape.len() != 2 {
            return None; // Must be 2D
        }

        let img_h = self.shape[0];
        let img_w = self.shape[1];
        let kh = kernel.shape[0];
        let kw = kernel.shape[1];

        if kh % 2 == 0 || kw % 2 == 0 {
            return None; // Kernel dimensions must be odd (3x3, 5x5, etc.) for symmetric padding.
        }

        let pad_h = kh / 2;
        let pad_w = kw / 2;

        // Output maintains input size (SAME padding via zero-extension)
        let mut output = Self::zeros(vec![img_h, img_w]);

        for i in 0..img_h {
            for j in 0..img_w {
                let mut sum = 0.0;

                for ki in 0..kh {
                    for kj in 0..kw {
                        let img_i = i as isize + ki as isize - pad_h as isize;
                        let img_j = j as isize + kj as isize - pad_w as isize;

                        // Zero-padding boundary mechanism
                        let pixel_val = if img_i >= 0 && img_i < img_h as isize && img_j >= 0 && img_j < img_w as isize {
                            self.data[(img_i as usize) * img_w + (img_j as usize)]
                        } else {
                            0.0
                        };

                        let kernel_val = kernel.data[ki * kw + kj];
                        sum += pixel_val * kernel_val;
                    }
                }
                output.data[i * img_w + j] = sum;
            }
        }
        Some(output)
    }

    /// Dilated (Atrous) 2D Convolution.
    /// Expands the kernel by inserting `dilation-1` zeros between kernel elements.
    /// Deepfake Usage: Modern GAN upscalers and neural codecs use atrous convolutions.
    /// To forensically replicate or identify what specific convolution a GAN applied,
    /// DACS must be able to reproduce dilated patterns natively.
    pub fn conv2d_dilated(&self, kernel: &Self, dilation: usize) -> Option<Self> {
        if self.shape.len() != 2 || kernel.shape.len() != 2 { return None; }
        if dilation == 0 { return None; }
        if dilation == 1 { return self.conv2d(kernel); } // Fall through to standard conv

        let img_h = self.shape[0];
        let img_w = self.shape[1];
        let kh = kernel.shape[0];
        let kw = kernel.shape[1];

        // Effective kernel size after dilation
        let eff_kh = (kh - 1) * dilation + 1;
        let eff_kw = (kw - 1) * dilation + 1;
        let pad_h = eff_kh / 2;
        let pad_w = eff_kw / 2;

        let mut output = Self::zeros(vec![img_h, img_w]);

        for i in 0..img_h {
            for j in 0..img_w {
                let mut sum = 0.0;
                for ki in 0..kh {
                    for kj in 0..kw {
                        let img_i = i as isize + (ki * dilation) as isize - pad_h as isize;
                        let img_j = j as isize + (kj * dilation) as isize - pad_w as isize;

                        let pixel_val = if img_i >= 0 && img_i < img_h as isize
                            && img_j >= 0 && img_j < img_w as isize
                        {
                            self.data[(img_i as usize) * img_w + (img_j as usize)]
                        } else {
                            0.0
                        };
                        sum += pixel_val * kernel.data[ki * kw + kj];
                    }
                }
                output.data[i * img_w + j] = sum;
            }
        }
        Some(output)
    }
}
