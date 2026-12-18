// Runs in Safari's page, so that what the user sees is Saved, logins included, and without a
// connection. Scripts and styles are left out: they are most of a large page and no text.
var ExtensionPreprocessingJS = {
    run: function (arguments) {
        // A PDF is downloaded and Imported as a Book; it has no page to take.
        if (document.contentType === "application/pdf") {
            arguments.completionFunction({ url: document.URL, contentType: document.contentType });
            return;
        }
        var page = document.documentElement.cloneNode(true);
        page.querySelectorAll("script, style, template").forEach(function (node) {
            node.remove();
        });
        arguments.completionFunction({ url: document.URL, html: page.outerHTML });
    },
};
