# Generated bindings with a zero-copy geometry path

Swift (and later Kotlin) talk to the core through bindings generated from interface files (ADR-0049; first UniFFI, which ADR-0049 replaced). Element geometry for changed Elements bypasses them and is exposed as raw buffers; clients cache it and apply the viewport transform themselves, so panning and zooming never cross the FFI boundary.
