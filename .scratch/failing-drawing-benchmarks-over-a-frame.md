# `make bench`: Drawing benchmarks miss the 8.3 ms frame budget

**Status:** needs-triage

Seen while adding the Tasks benchmark (Drawing code untouched), MacBook Air M1, release:

- `input_events_in_5000_elements_take_under_a_frame`: box-select step took 20 ms (docs: 4.4 ms)
- `gestures_on_a_selection_of_5000_elements_take_under_a_frame_per_step`: move start took 28 ms

May be machine load or a regression since R15; re-run on an idle machine, then bisect.
