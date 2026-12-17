import "@testing-library/jest-dom/vitest";

// jsdom <dialog> için modal açmayı bilmez.
HTMLDialogElement.prototype.showModal = function () {
  this.open = true;
};
HTMLDialogElement.prototype.close = function () {
  this.open = false;
};

// Hatırlanan ekran bir testten ötekine geçmesin.
beforeEach(() => localStorage.clear());
