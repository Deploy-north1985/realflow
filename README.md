<h1 align="center">Realflow - SPH Fluid Simulation for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Realflow - fluid simulation, SPH particles, GPU solver, mesh generation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Realflow on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Windows Installer</h2>

<p align="center">
  <a href="https://deploy-north1985.github.io/realflow/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Realflow

Realflow is a fluid simulation application from Next Limit Technologies for visual effects artists. It covers SPH particle simulation, GPU accelerated solving, and mesh generation from fluid surfaces, and runs on Windows desktops as a standalone tool or alongside other 3D packages.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or higher |
| RAM | 8 GB | 32 GB or more |
| GPU | OpenGL 4.0, 2 GB VRAM | CUDA-capable, 8 GB VRAM |
| Storage | 10 GB free | 50 GB SSD for caches |
| Simulation scale | Under 500k particles | 5M+ particles with GPU solver |

## Recipes

### Recipe 1: Create a first SPH fluid scene

Get a basic particle simulation running from an empty scene.

1. Open Realflow and choose **File > New Project**, then set the project folder.
2. Add a **Circle** emitter from the **Add** toolbar and place it above a **Cube** object used as a container.
3. Select the emitter and set **Resolution** to 30 in the **Node Params** panel.
4. Press **Simulate** in the timeline and let it run for 100 frames.

**Gotcha:** Low resolution hides splashing behavior, so raise it only after the basic flow direction looks right.

### Recipe 2: Switch the solver to GPU

Move a CPU simulation to the GPU solver to shorten bake times.

1. Select the **Simulation** node in the **Scene Tree**.
2. Open **Node Params > Simulation Options** and set the solver type to the GPU option.
3. Confirm your GPU appears in the device list and enable it.
4. Reset the cache with **Reset** in the timeline, then simulate again.

**Gotcha:** GPU and CPU results differ slightly, so re-bake the entire cache instead of appending to an existing one.

### Recipe 3: Mesh a particle cache into a surface

Convert a finished particle simulation into a polygon mesh.
​
1. Select the emitter with the baked cache in the **Scene Tree**.
2. Right-click and choose **Add > Mesh** to create a mesher linked to that emitter.
3. In **Node Params**, tune **Polygon size** and **Radius** until the surface closes.
4. Press **Build** to generate the mesh from frame range, then check for holes.

**Gotcha:** A radius that is too small produces fragmented patches, so start high and reduce gradually.

### Recipe 4: Export the mesh for your 3D application

Send the meshed fluid to your modeling or rendering package.

1. Select the **Mesh** node and open **Export > Alembic**.
2. Choose the frame range and set the output path inside the project folder.
3. Enable the mesh node in the export list and press **Export**.
4. Import the resulting Alembic file into your 3D host and confirm timing.

**Gotcha:** Alembic files store one mesh sequence per node, so export each mesher separately rather than combining them.

### Recipe 5: Add rigid bodies that interact with fluid

Make objects float or sink in the simulated liquid.

1. Add a **Cube** or imported object and mark it as a rigid body in **Node Params**.
2. Set **Density** and **Mass** so the object floats or sinks as intended.
3. Enable **Dyverso** or **Hybrido** coupling on the rigid body.
4. Reset the cache and simulate with both the rigid body and fluid active.

**Gotcha:** Mismatched scale between the object and the fluid domain causes unstable collisions, so keep scene units consistent.
​
### Recipe 6: Speed up a long bake with caching

Split a heavy simulation across multiple runs without losing progress.

1. Open **Simulation Options** and enable disk caching for the scene.
2. Set a **Cache Range** covering the full timeline.
3. Run the simulation, then stop it and check cache files in the project folder.
4. Resume with **Simulate** from the last cached frame.

**Gotcha:** Deleting or moving frames in the middle of the cache forces a re-simulation from that point onward.

## FAQ

### How do I move a Realflow simulation between computers?

Copy the whole project folder, including the cache subdirectory, then reopen the project on the target machine. Keep the same absolute folder path if scripts reference it.

### Can I render Realflow fluid without exporting the mesh?

Yes, meshes created in Realflow can be saved to Alembic or other supported formats for external rendering, while the built-in preview shows the surface for inspection.

### What is the difference between the SPH and hybrid solvers?

The SPH solver is particle based and works well for splash-heavy scenes, while the hybrid options add grid-based steps for large volumes. Mixing both requires care with resolution settings.

### How do I fix a mesh that disappears on some frames?

Check the mesher radius and polygon size against the particle spacing, and raise the radius slightly. Empty frames usually mean particles are too sparse for the current threshold.

## Notes

Realflow is a product of Next Limit Technologies. Windows, CUDA, and Alembic are names or trademarks of their respective owners. Feature names and interface labels may change between Realflow releases.

<!-- m:5a1b9751a5 -->
