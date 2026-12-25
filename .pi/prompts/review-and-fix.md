---
description: Review and fix the 5 most impactful findings across the codebase
argument-hint: "[additional args]"
---
Please review the current project. Pay special attention to (in the specified order):

- software-design
- modularity - what can be moved to the core?
- reducing app bundle size
- lower memory usage
- performance

hand off the implementation of the 5 most impactful findings to a subagent by passing a prompt to the command "pi --model anthropic/claude-opus-5-6:medium -p". and commit when you're done.

$ARGUMENTS
