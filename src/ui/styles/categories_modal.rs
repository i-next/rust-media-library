pub const CATEGORIES_MODAL_CSS: &str = r#"
    /* --- Bouton d'ouverture --- */
    .folder-ia-button {
    padding: 0.6rem 1.2rem;
    background: #4f46e5;
    color: white;
    border: none;
    border-radius: 8px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.2s ease, transform 0.1s ease;
    }
    .folder-ia-button:hover { background: #4338ca; }
    .folder-ia-button:active { transform: scale(0.98); }

    /* --- Backdrop --- */
    .modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.55);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
    animation: fadeIn 0.2s ease-out;
    padding: 1rem;
    }

    /* --- Contenu de la modale --- */
    .modal-content {
    background: #ffffff;
    border-radius: 14px;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.25);
    width: 100%;
    max-width: 520px;
    max-height: 90vh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    animation: slideUp 0.25s ease-out;
    }

    /* --- En-tête --- */
    .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.25rem 1.5rem;
    border-bottom: 1px solid #e5e7eb;
    }

    .modal-title {
    margin: 0;
    font-size: 1.15rem;
    font-weight: 600;
    color: #111827;
    }

    .modal-close {
    background: transparent;
    border: none;
    font-size: 1.1rem;
    color: #6b7280;
    cursor: pointer;
    width: 32px;
    height: 32px;
    border-radius: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.15s ease, color 0.15s ease;
    }
    .modal-close:hover { background: #f3f4f6; color: #111827; }

    /* --- Corps --- */
    .modal-body {
    padding: 1.5rem;
    color: #374151;
    line-height: 1.5;
    overflow-y: auto;
    flex: 1;
    }

    /* --- Pied de page --- */
    .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 0.75rem;
    padding: 1rem 1.5rem;
    border-top: 1px solid #e5e7eb;
    background: #f9fafb;
    }

    /* --- Boutons --- */
    .btn {
    padding: 0.6rem 1.25rem;
    border-radius: 8px;
    font-size: 0.95rem;
    font-weight: 500;
    cursor: pointer;
    border: 1px solid transparent;
    transition: background 0.15s ease, color 0.15s ease, transform 0.1s ease;
    }
    .btn:active { transform: scale(0.97); }

    .btn-primary {
    background: #4f46e5;
    color: white;
    }
    .btn-primary:hover { background: #4338ca; }

    .btn-secondary {
    background: white;
    color: #374151;
    border-color: #d1d5db;
    }
    .btn-secondary:hover { background: #f3f4f6; }

    /* --- Animations --- */
    @keyframes fadeIn {
    from { opacity: 0; }
    to   { opacity: 1; }
    }
    @keyframes slideUp {
    from { opacity: 0; transform: translateY(12px) scale(0.98); }
    to   { opacity: 1; transform: translateY(0) scale(1); }
    }
"#;