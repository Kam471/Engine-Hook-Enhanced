@echo off
rem Every test of the build, one group after the other. A failed group does not stop the others.
setlocal
cd /d "%~dp0enginehook source" || exit /b 1
set CARGO="%USERPROFILE%\.cargo\bin\cargo.exe"
set BAD=0
%CARGO% test -p enginehook-d3d12 --lib --features nvidia streamline || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia console::list || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia haptics || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia max_ray_tracing || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia speed_limiter || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia overlay::panel || set /a BAD+=1
%CARGO% test -p enginehook-settings --lib || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia neural || set /a BAD+=1
%CARGO% test -p enginehook-cache --lib shared || set /a BAD+=1
%CARGO% test -p enginehook-text || set /a BAD+=1
%CARGO% test -p enginehook --features nvidia launcher || set /a BAD+=1
%CARGO% test -p enginehook --features nvidia vicehook || set /a BAD+=1
%CARGO% test -p enginehook --features nvidia shader_heap || set /a BAD+=1
%CARGO% test -p enginehook --features nvidia developer_mode || set /a BAD+=1
%CARGO% test -p enginehook-pads --lib || set /a BAD+=1
%CARGO% test -p enginehook-game --lib prompts || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia impulse || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia governor || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia present::compose || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia grade || set /a BAD+=1
%CARGO% test -p enginehook-shader-tuning --lib || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia savings || set /a BAD+=1
%CARGO% test -p enginehook-core --lib || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia machine::memory || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia machine::card || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib --features nvidia resource::alloc || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia dstorage::textures || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia texture_detail || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib --features nvidia bvh_memory || set /a BAD+=1
echo TESTS DONE, groups with a failure: %BAD%
exit /b 0
