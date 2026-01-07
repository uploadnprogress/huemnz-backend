#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[frame_support::pallet]
pub mod pallet {
	use frame_support::pallet_prelude::*;
	use frame_system::pallet_prelude::*;

	#[pallet::pallet]
	pub struct Pallet<T>(_);

	#[pallet::config]
	pub trait Config: frame_system::Config {
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
	}

	#[pallet::storage]
	#[pallet::getter(fn account_token)]
	pub(super) type AccountToToken<T: Config> = StorageMap<_, Blake2_128Concat, T::AccountId, u32, ValueQuery>;

	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		SBTMinted { who: T::AccountId, token_id: u32 },
	}

	#[pallet::error]
	pub enum Error<T> {
		TokenAlreadyExists,
		TransferForbidden,
	}

	#[pallet::call]
	impl<T: Config> Pallet<T> {
		#[pallet::call_index(0)]
		#[pallet::weight(10_000)]
		pub fn mint_sbt(origin: OriginFor<T>, receiver: T::AccountId, token_id: u32) -> DispatchResult {
			ensure_root(origin)?; // Only the system can issue identity tokens
			
			ensure!(!AccountToToken::<T>::contains_key(&receiver), Error::<T>::TokenAlreadyExists);
			
			AccountToToken::<T>::insert(&receiver, token_id);
			Self::deposit_event(Event::SBTMinted { who: receiver, token_id });
			Ok(())
		}

		// Note: We are intentionally NOT implementing a transfer function here.
		// By omitting it, and gating the storage, these tokens are "Soulbound".
	}
}