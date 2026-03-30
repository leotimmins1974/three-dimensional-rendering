
# Three Dimensional Renderer

## A small bare-bones renderer used for my projects

### Current implementation

Can render objects as points with perspective.

### TODO

- UV Textures
- Lighting & Shading
- Optimise the view matrix by pre-calculating it
- Anti-Aliasing

### Bugs

-   (unverified) math::projection() may clip points that are off screen. 
    This should be handled by the Buffers draw functions to allow for shading.
