import '@testing-library/jest-dom/vitest';

// jsdom (31.1 on) has setPointerCapture, but its simulated pointer never has a pressed button, so
// the call throws NotFoundError for every dispatched pointer event. A row drag captures the pointer
// when it starts; the tests fake hit-testing and do not depend on capture.
Element.prototype.setPointerCapture = () => {};
