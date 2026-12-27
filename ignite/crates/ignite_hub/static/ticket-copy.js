// Cirrus replaces the heading during navigation, so handle clicks at the document.
document.addEventListener("click", async (event) => {
    const button = event.target.closest?.("[data-copy-ticket]");
    if (!button) return;
    const status = button.parentElement.querySelector("[data-copy-ticket-status]");

    try {
        // Safari requires the write to start during the tap or keyboard activation.
        await navigator.clipboard.writeText(button.textContent);
        status.textContent = "Copied";
    } catch {
        status.textContent = "Could not copy ticket ID";
    }
});
