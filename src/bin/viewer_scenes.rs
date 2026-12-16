/// An example's three.js name: its module's, unless the table gives one.
/// Three's `webgpu_textures_2d-array_compressed` has a hyphen, which a Rust
/// module name cannot.
macro_rules! example_name {
    ($module:ident) => {
        stringify!($module)
    };
    ($module:ident $name:literal) => {
        $name
    };
}

/// The example's `init()`, driven to completion when it is `async` — a row
/// that ends in `await`, for a page whose `init()` awaits something. Native
/// code can block, and the futures a port's `init()` awaits (a readback) are
/// already finished natively, so blocking on them is free.
macro_rules! example_init {
    ($module:ident) => {
        $module::init()
    };
    ($module:ident await) => {
        pollster::block_on($module::init())
    };
}

// Read by both the viewer and the manifest generator. Keep indices stable.
examples! {
    web DepthTexture, webgpu_depth_texture, "../../examples/webgpu_depth_texture.rs";
    web InstanceMesh, webgpu_instance_mesh, "../../examples/webgpu_instance_mesh.rs";
    web MaterialsBasic, webgpu_materials_basic, "../../examples/webgpu_materials_basic.rs";
    web Rtt, webgpu_rtt, "../../examples/webgpu_rtt.rs";
    web LightsPhong, webgpu_lights_phong, "../../examples/webgpu_lights_phong.rs";
    web Morphtargets, webgpu_morphtargets, "../../examples/webgpu_morphtargets.rs";
    web Shadowmap, webgpu_shadowmap, "../../examples/webgpu_shadowmap.rs";
    web LightsPhysical, webgpu_lights_physical, "../../examples/webgpu_lights_physical.rs";
    web PostprocessingMasking, webgpu_postprocessing_masking, "../../examples/webgpu_postprocessing_masking.rs";
    web TslGalaxy, webgpu_tsl_galaxy, "../../examples/webgpu_tsl_galaxy.rs";
    web Skinning, webgpu_skinning, "../../examples/webgpu_skinning.rs";
    web MeshBatch, webgpu_mesh_batch, "../../examples/webgpu_mesh_batch.rs";
    web PostprocessingRadialBlur, webgpu_postprocessing_radial_blur, "../../examples/webgpu_postprocessing_radial_blur.rs";
    web Materials, webgpu_materials, "../../examples/webgpu_materials.rs";
    web PostprocessingSsaa, webgpu_postprocessing_ssaa, "../../examples/webgpu_postprocessing_ssaa.rs";
    web PmremCubemap, webgpu_pmrem_cubemap, "../../examples/webgpu_pmrem_cubemap.rs";
    web PostprocessingBloomSelective, webgpu_postprocessing_bloom_selective, "../../examples/webgpu_postprocessing_bloom_selective.rs";
    web ComputePoints, webgpu_compute_points, "../../examples/webgpu_compute_points.rs";
    web LinesFat, webgpu_lines_fat, "../../examples/webgpu_lines_fat.rs";
    web LinesFatRaycasting, webgpu_lines_fat_raycasting, "../../examples/webgpu_lines_fat_raycasting.rs";
    web PmremTest, webgpu_pmrem_test, "../../examples/webgpu_pmrem_test.rs";
    web PostprocessingDifference, webgpu_postprocessing_difference, "../../examples/webgpu_postprocessing_difference.rs";
    web PostprocessingDirect, webgpu_postprocessing_direct, "../../examples/webgpu_postprocessing_direct.rs";
    web FurnaceTest, webgpu_furnace_test, "../../examples/webgpu_furnace_test.rs";
    web PostprocessingAnamorphic, webgpu_postprocessing_anamorphic, "../../examples/webgpu_postprocessing_anamorphic.rs";
    web PmremScene, webgpu_pmrem_scene, "../../examples/webgpu_pmrem_scene.rs";
    web PostprocessingBloom, webgpu_postprocessing_bloom, "../../examples/webgpu_postprocessing_bloom.rs";
    web MaterialsEnvmaps, webgpu_materials_envmaps, "../../examples/webgpu_materials_envmaps.rs";
    web MaterialsCubemapMipmaps, webgpu_materials_cubemap_mipmaps, "../../examples/webgpu_materials_cubemap_mipmaps.rs";
    web PostprocessingBloomEmissive, webgpu_postprocessing_bloom_emissive, "../../examples/webgpu_postprocessing_bloom_emissive.rs";
    web InstanceUniform, webgpu_instance_uniform, "../../examples/webgpu_instance_uniform.rs";
    web TslInteroperability, webgpu_tsl_interoperability, "../../examples/webgpu_tsl_interoperability.rs";
    web PmremEquirectangular, webgpu_pmrem_equirectangular, "../../examples/webgpu_pmrem_equirectangular.rs";
    web PostprocessingCa, webgpu_postprocessing_ca, "../../examples/webgpu_postprocessing_ca.rs";
    web LoaderGltf, webgpu_loader_gltf, "../../examples/webgpu_loader_gltf.rs";
    web Mrt, webgpu_mrt, "../../examples/webgpu_mrt.rs";
    web CustomFogBackground, webgpu_custom_fog_background, "../../examples/webgpu_custom_fog_background.rs";
    web LoaderGltfSheen, webgpu_loader_gltf_sheen, "../../examples/webgpu_loader_gltf_sheen.rs";
    web Deferred, webgpu_deferred, "../../examples/webgpu_deferred.rs";
    web LoaderGltfAnisotropy, webgpu_loader_gltf_anisotropy, "../../examples/webgpu_loader_gltf_anisotropy.rs";
    web LoaderGltfTransmission, webgpu_loader_gltf_transmission, "../../examples/webgpu_loader_gltf_transmission.rs";
    web MaterialsTextureManualmipmap, webgpu_materials_texture_manualmipmap, "../../examples/webgpu_materials_texture_manualmipmap.rs";
    web TslVfxFlames, webgpu_tsl_vfx_flames, "../../examples/webgpu_tsl_vfx_flames.rs";
    web ProceduralTexture, webgpu_procedural_texture, "../../examples/webgpu_procedural_texture.rs";
    web PostprocessingSobel, webgpu_postprocessing_sobel, "../../examples/webgpu_postprocessing_sobel.rs";
    web PostprocessingFxaa, webgpu_postprocessing_fxaa, "../../examples/webgpu_postprocessing_fxaa.rs";
    web PostprocessingTransition, webgpu_postprocessing_transition, "../../examples/webgpu_postprocessing_transition.rs";
    web TslRagingSea, webgpu_tsl_raging_sea, "../../examples/webgpu_tsl_raging_sea.rs";
    web TslAngularSlicing, webgpu_tsl_angular_slicing, "../../examples/webgpu_tsl_angular_slicing.rs";
    web Textures2dArrayCompressed, webgpu_textures_2d_array_compressed, "../../examples/webgpu_textures_2d-array_compressed.rs", "webgpu_textures_2d-array_compressed";
    web ComputeTexture, webgpu_compute_texture, "../../examples/webgpu_compute_texture.rs";
    web VolumePerlin, webgpu_volume_perlin, "../../examples/webgpu_volume_perlin.rs";
    web ShadowmapVsm, webgpu_shadowmap_vsm, "../../examples/webgpu_shadowmap_vsm.rs";
    web ShadowmapPointlight, webgpu_shadowmap_pointlight, "../../examples/webgpu_shadowmap_pointlight.rs";
    web StructDrawindirect, webgpu_struct_drawindirect, "../../examples/webgpu_struct_drawindirect.rs";
    web Particles, webgpu_particles, "../../examples/webgpu_particles.rs";
    web Clearcoat, webgpu_clearcoat, "../../examples/webgpu_clearcoat.rs";
    web ModifierCurve, webgpu_modifier_curve, "../../examples/webgpu_modifier_curve.rs";
    web CameraArray, webgpu_camera_array, "../../examples/webgpu_camera_array.rs";
    web Sprites, webgpu_sprites, "../../examples/webgpu_sprites.rs";
    web InstanceSprites, webgpu_instance_sprites, "../../examples/webgpu_instance_sprites.rs";
    web MaterialsToon, webgpu_materials_toon, "../../examples/webgpu_materials_toon.rs";
    web Occlusion, webgpu_occlusion, "../../examples/webgpu_occlusion.rs";
    web FogHeight, webgpu_fog_height, "../../examples/webgpu_fog_height.rs";
    web ShadowmapOpacity, webgpu_shadowmap_opacity, "../../examples/webgpu_shadowmap_opacity.rs";
    web MultipleRendertargets, webgpu_multiple_rendertargets, "../../examples/webgpu_multiple_rendertargets.rs";
    web MultipleRendertargetsReadback, webgpu_multiple_rendertargets_readback, "../../examples/webgpu_multiple_rendertargets_readback.rs";
    web Texturegrad, webgpu_texturegrad, "../../examples/webgpu_texturegrad.rs";
    web Texturegather, webgpu_texturegather, "../../examples/webgpu_texturegather.rs";
    web LightsSelective, webgpu_lights_selective, "../../examples/webgpu_lights_selective.rs";
    web LoaderGltfCompressed, webgpu_loader_gltf_compressed, "../../examples/webgpu_loader_gltf_compressed.rs";
    web Equirectangular, webgpu_equirectangular, "../../examples/webgpu_equirectangular.rs";
    web SkinningPoints, webgpu_skinning_points, "../../examples/webgpu_skinning_points.rs";
    web InstancePoints, webgpu_instance_points, "../../examples/webgpu_instance_points.rs";
    web TexturesPartialupdate, webgpu_textures_partialupdate, "../../examples/webgpu_textures_partialupdate.rs";
    web Layers, webgpu_layers, "../../examples/webgpu_layers.rs";
    web LoaderGltfDiffuseRoughness, webgpu_loader_gltf_diffuse_roughness, "../../examples/webgpu_loader_gltf_diffuse_roughness.rs";
    web CubemapMix, webgpu_cubemap_mix, "../../examples/webgpu_cubemap_mix.rs";
    web Mirror, webgpu_mirror, "../../examples/webgpu_mirror.rs";
    web TslHalftone, webgpu_tsl_halftone, "../../examples/webgpu_tsl_halftone.rs";
    web TslEarth, webgpu_tsl_earth, "../../examples/webgpu_tsl_earth.rs";
    web Lightprobe, webgpu_lightprobe, "../../examples/webgpu_lightprobe.rs";
    web LightprobeCubecamera, webgpu_lightprobe_cubecamera, "../../examples/webgpu_lightprobe_cubecamera.rs", await;
    web Sky, webgpu_sky, "../../examples/webgpu_sky.rs";
    web Backdrop, webgpu_backdrop, "../../examples/webgpu_backdrop.rs";
    web PostprocessingMotionBlur, webgpu_postprocessing_motion_blur, "../../examples/webgpu_postprocessing_motion_blur.rs";
    web Portal, webgpu_portal, "../../examples/webgpu_portal.rs";
    viewer PostprocessingTraa, webgpu_postprocessing_traa, "../../examples/webgpu_postprocessing_traa.rs";
    web DisplayStereo, webgpu_display_stereo, "../../examples/webgpu_display_stereo.rs";
    web Ocean, webgpu_ocean, "../../examples/webgpu_ocean.rs";
    viewer Water, webgpu_water, "../../examples/webgpu_water.rs";
    viewer PostprocessingAo, webgpu_postprocessing_ao, "../../examples/webgpu_postprocessing_ao.rs";
    web PostprocessingGodrays, webgpu_postprocessing_godrays, "../../examples/webgpu_postprocessing_godrays.rs";
    web PostprocessingLensflare, webgpu_postprocessing_lensflare, "../../examples/webgpu_postprocessing_lensflare.rs";
    web PostprocessingDofBasic, webgpu_postprocessing_dof_basic, "../../examples/webgpu_postprocessing_dof_basic.rs";
    viewer PostprocessingDof, webgpu_postprocessing_dof, "../../examples/webgpu_postprocessing_dof.rs";
    web PostprocessingSsr, webgpu_postprocessing_ssr, "../../examples/webgpu_postprocessing_ssr.rs";
    viewer PostprocessingSmaa, webgpu_postprocessing_smaa, "../../examples/webgpu_postprocessing_smaa.rs";
    viewer PostprocessingPixel, webgpu_postprocessing_pixel, "../../examples/webgpu_postprocessing_pixel.rs";
    viewer PostprocessingSsgi, webgpu_postprocessing_ssgi, "../../examples/webgpu_postprocessing_ssgi.rs";
    viewer PostprocessingSss, webgpu_postprocessing_sss, "../../examples/webgpu_postprocessing_sss.rs";
    web Postprocessing3dlut, webgpu_postprocessing_3dlut, "../../examples/webgpu_postprocessing_3dlut.rs";
    web PostprocessingOutline, webgpu_postprocessing_outline, "../../examples/webgpu_postprocessing_outline.rs";
    web Oit, webgpu_oit, "../../examples/webgpu_oit.rs";
    viewer PostprocessingRetro, webgpu_postprocessing_retro, "../../examples/webgpu_postprocessing_retro.rs";
    viewer PostprocessingSsrDenoise, webgpu_postprocessing_ssr_denoise, "../../examples/webgpu_postprocessing_ssr_denoise.rs";
    viewer UpscalingFsr1, webgpu_upscaling_fsr1, "../../examples/webgpu_upscaling_fsr1.rs";
    web Clipping, webgpu_clipping, "../../examples/webgpu_clipping.rs";
    web ClippingStencil, webgpu_clipping_stencil, "../../examples/webgpu_clipping_stencil.rs";
    web LoaderGltfIridescence, webgpu_loader_gltf_iridescence, "../../examples/webgpu_loader_gltf_iridescence.rs";
    web MaterialsTransmission, webgpu_materials_transmission, "../../examples/webgpu_materials_transmission.rs";
    viewer UpscalingTaau, webgpu_upscaling_taau, "../../examples/webgpu_upscaling_taau.rs";
}
