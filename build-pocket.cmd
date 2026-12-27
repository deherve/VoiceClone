@echo off
rem Compile le serveur Pocket TTS (pockettts.cpp de ServeurpersoCom, licence MIT ; modele Pocket TTS de Kyutai, CC-BY 4.0) en
rem version PROCESSEUR seulement et le range dans release-assets\pocket, d'ou scripts\release.ps1 le prend. Sur un modele de
rem cette taille (~100 M de parametres) le processeur est plus rapide que Vulkan : pas de DLL Vulkan, pas de memoire video.
rem Necessite git, CMake, Ninja (livre avec Visual Studio Build Tools) et Visual Studio Build Tools.
rem Version compilee et testee : commit 0faec46 de https://github.com/ServeurpersoCom/pockettts.cpp
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
cd /d %~dp0
if not exist vendor\pockettts git clone --recurse-submodules https://github.com/ServeurpersoCom/pockettts.cpp.git vendor\pockettts || exit /b 1
git -C vendor\pockettts checkout 0faec46 || exit /b 1
git -C vendor\pockettts submodule update --init --recursive || exit /b 1
cd vendor\pockettts
if not exist build-cpu mkdir build-cpu
cd build-cpu
cmake .. -G Ninja -DCMAKE_BUILD_TYPE=Release -DGGML_VULKAN=OFF -DCMAKE_C_COMPILER=cl -DCMAKE_CXX_COMPILER=cl || exit /b 1
cmake --build . -j 8 || exit /b 1
cd ..\..\..
if not exist release-assets\pocket mkdir release-assets\pocket
copy /y vendor\pockettts\build-cpu\tts-server.exe release-assets\pocket\pocket-tts-server.exe >nul
for %%f in (ggml.dll ggml-base.dll ggml-cpu.dll) do copy /y vendor\pockettts\build-cpu\%%f release-assets\pocket\ >nul
copy /y vendor\pockettts\LICENSE release-assets\pocket\pocket-LICENSE.txt >nul
copy /y vendor\pockettts\ggml\LICENSE release-assets\pocket\pocket-ggml-LICENSE.txt >nul
(
echo Pocket TTS engine: pockettts.cpp ^(MIT^) by Serveurperso, commit 0faec46, built CPU-only with ggml ^(MIT^).
echo Model Pocket TTS by Kyutai, licensed CC-BY 4.0 ^(https://huggingface.co/kyutai/pocket-tts^); GGUF conversions by
echo Serveurperso ^(https://huggingface.co/Serveurperso/pocket-tts-GGUF^). Downloaded on demand from Settings ^> Models.
echo Do not use a cloned voice without the consent of the person it belongs to.
) > release-assets\pocket\pocket-NOTICE.txt
echo Serveur Pocket TTS pret dans release-assets\pocket
