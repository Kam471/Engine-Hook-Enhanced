@echo off
rem Every test of the build, one group after the other. A failed group does not stop the others.
setlocal
cd /d "%~dp0enginehook source" || exit /b 1
set CARGO="%USERPROFILE%\.cargo\bin\cargo.exe"
set BAD=0
%CARGO% test -p enginehook-d3d12 --lib streamline || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib console::list || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib haptics || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib max_ray_tracing || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib speed_limiter || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib overlay::panel || set /a BAD+=1
%CARGO% test -p enginehook-settings --lib || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib neural || set /a BAD+=1
%CARGO% test -p enginehook-cache --lib shared || set /a BAD+=1
%CARGO% test -p enginehook-text || set /a BAD+=1
%CARGO% test -p enginehook launcher || set /a BAD+=1
%CARGO% test -p enginehook vicehook || set /a BAD+=1
%CARGO% test -p enginehook shader_heap || set /a BAD+=1
%CARGO% test -p enginehook developer_mode || set /a BAD+=1
%CARGO% test -p enginehook-pads --lib || set /a BAD+=1
%CARGO% test -p enginehook-game --lib prompts || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib impulse || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib governor || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib present::compose || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib grade || set /a BAD+=1
%CARGO% test -p enginehook-shader-tuning --lib || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib savings || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib streets || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib at_speed || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib leave_out || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib pipeline::prepare || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib descriptor::sampler || set /a BAD+=1
%CARGO% test -p enginehook-hle --lib lifecycle || set /a BAD+=1
%CARGO% test -p enginehook-hle --lib last_used || set /a BAD+=1
%CARGO% test -p enginehook prompt_choice || set /a BAD+=1
%CARGO% test -p enginehook-core --lib || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib machine::memory || set /a BAD+=1
%CARGO% test -p enginehook-d3d12 --lib texture:: || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib dstorage || set /a BAD+=1
%CARGO% test -p enginehook-adapter --lib bvh_memory || set /a BAD+=1
echo TESTS DONE, groups with a failure: %BAD%
exit /b 0
