# BooksUITests.testAddingAHighlightCommentOpensTheKeyboard fails

Status: needs-triage

Fails every run on the iPhone 15 Pro simulator, also on `main` without local changes (BooksUITests.swift:84): the long press on the word at (0.25, 0.415) never brings up the "Highlight" menu item, so tapping it finds no match.
