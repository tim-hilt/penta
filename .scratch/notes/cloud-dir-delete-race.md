# Deleting a cloud Folder can take a Note uploaded meanwhile

Status: resolved

Notes are flat since `notes-tags`, so Sync deletes no cloud directory any more (`Storage` has no `delete_dir`).

Found reviewing the Notes Sync (issues 14–15). WebDAV, Google Drive and OneDrive delete a directory with what is in it (`Storage::delete_dir`). The step decides a cloud directory is empty from its listing. If another Device uploads a Note into it after that listing, and then remembers the upload (its `remember_uploads` listing sees the blob) before this Device's `DeleteCloudDir` goes out, the Note is deleted in the cloud. That Device's next step then Deletes it locally, so the Note is lost. The window is one step's duration. The directory storage (iCloud Drive) is safe because `remove_dir` refuses a directory that isn't empty.

Possible fix: before deleting, list the one directory again (WebDAV `PROPFIND` Depth 1) or make the delete conditional (OneDrive `If-Match` on the folder's eTag).
