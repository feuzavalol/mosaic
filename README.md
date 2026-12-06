# Mosaic
## Apply a Voronoi-style mosaic effect to an image
### A tiny, feature-poor CLI tool to apply a mosaic effect on images

This tool provides different mode of mosaic: random, which selects nodes in a random way, random-grid which selects nodes in a grid, rather than in a totally random way, and pixel which selects nodes at regular intervals within the input image

## Examples
Original Image             |  Transformed Image 
:-------------------------:|:-------------------------:
![Original image](images/nesos.jpg) | ![(ultra-high resolution)](images/nesos-mosaic.png)

### Small caveats
Beaware that the tool is not optimized, and is painfully slow. \
The mosaic effect can take up to a few minutes to apply to an image.

# How to install
```
git clone https://github.com/feuzavalol/mosaic.git
cd mosaic
cargo build
```

# How to use the tool
### Basic usage (with default settings)
```
cargo run <input-image-path> <output-image-path>
```
#### For example
```
cargo run images/nesos.jpg images/output.png
```
### Changing the parameters
```
Usage: mosaic [OPTIONS] <INPUT> <OUTPUT>

Arguments:
  <INPUT>   Input image (png, jpg, ...)
  <OUTPUT>  Output image (format deduced from the extension)

Options:
  -m, --mode <MODE>              How the cell centers are placed [default: random-grid] [possible values: random, random-grid, pixel]
  -n, --nodes <NODES>            Exact number of cells (overrides --resolution)
  -r, --resolution <RESOLUTION>  Named cell count for the chosen mode [default: medium-high] [possible values: ultra-low, low, medium-low, medium-high, high, ultra-high]
  -e, --edges                    Blend colors along the borders between cells
  -h, --help                     Print help
```

