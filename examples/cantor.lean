-- Nun 'mpurtà niente: 'a suriettività 'a definimmo cu 'o core sulo
def Surj {α β : Type} (f : α → β) : Prop :=
  ∀ b : β, ∃ a : α, f a = b

theorem cantor_no_surjection (α : Type) (f : α → Set α) : ¬ Surj f := by
  intro hf
  -- Facimm 'o mucchio diagonale S = {x | x nun sta 'int'a f x}
  let S : Set α := fun x => x ∉ f x
  -- Siccomme f è suriettiva, ce stà n'a tale ca f a = S
  obtain ⟨a, ha⟩ := hf S
  -- Mo' dimustrammo ca a sta 'int'a S si e sulo si a nun ce sta
  have h : a ∈ S ↔ a ∉ S := by
    constructor
    · intro hS
      -- hS : a sta 'int'a S, vale a dicere a nun sta 'int'a f a
      -- Siccomme f a = S, tenimm ca a nun sta 'int'a S
      rwa [ha] at hS
    · intro hS
      -- hS : a nun sta 'int'a S
      -- Siccomme f a = S, a nun sta 'int'a f a
      -- Pe' comme avimmo definito S, a sta 'int'a S
      rw [ha] at hS
      exact hS
  -- Da h vene fore 'na contraddizione (nisciuna proposizione è 'a stessa cosa d'a negazione soja)
  exact h.mp (fun hS => h.mpr hS hS) (fun hS => h.mp hS hS)
