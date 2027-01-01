// Asks "Are you sure?" in our own pixel-style dialog, instead of the
// browser's plain confirm() box. A form asks first if it has
// data-confirm="The question?".
document.addEventListener('DOMContentLoaded', () => {
  const dialog = document.getElementById('confirm-dialog');
  const message = document.getElementById('confirm-message');
  let waiting = null;  // the form that waits for an answer

  document.addEventListener('submit', (event) => {
    const form = event.target;
    if (!form.dataset.confirm) {
      return;
    }
    event.preventDefault();
    waiting = form;
    message.textContent = form.dataset.confirm;
    dialog.returnValue = '';
    dialog.showModal();
  });

  // Closed by a button, or by Escape (which counts as "Cancel")
  dialog.addEventListener('close', () => {
    if (dialog.returnValue === 'yes') {
      waiting.submit();
    }
    waiting = null;
  });
});