use std::{any::TypeId, fmt, hash};

#[cfg(feature = "hot-reloading")]
use crate::cache::WeakAssetCache;
use crate::{Asset, AssetCache, Error, SharedString, entry::CacheEntry};

impl TypeInner {
    const fn of<T: Asset>() -> &'static Self {
        fn load<T: Asset>(cache: &AssetCache, id: SharedString) -> Result<CacheEntry, Error> {
            match T::load(cache, &id) {
                Ok(asset) => Ok(CacheEntry::new(asset, id, cache.is_hot_reloaded())),
                Err(err) => Err(Error::new(id, err)),
            }
        }

        const {
            &Self {
                hot_reloaded: T::HOT_RELOADED,
                type_id: TypeId::of::<T>(),
                load: load::<T>,
            }
        }
    }
}

#[allow(dead_code)]
pub(crate) struct TypeInner {
    pub hot_reloaded: bool,
    pub type_id: TypeId,
    pub load: fn(&AssetCache, id: SharedString) -> Result<CacheEntry, Error>,
}

/// A structure to represent the type on an [`Asset`].
///
/// This is an equivalent of [`TypeId`] but specialized for `Asset` types. In
/// particular, it is needed for [`AssetCache::load_untyped`].
#[derive(Clone, Copy)]
pub struct AssetType(pub(crate) &'static TypeInner);

impl AssetType {
    /// Creates an `AssetType` for type `T`.
    #[inline]
    pub const fn of<T: Asset>() -> Self {
        Self(TypeInner::of::<T>())
    }

    /// Returns the `TypeId` of the type for which `self` was created.
    pub const fn type_id(&self) -> TypeId {
        self.0.type_id
    }
}

impl hash::Hash for AssetType {
    #[inline]
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.0.type_id.hash(state);
    }
}

impl PartialEq for AssetType {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.0.type_id == other.0.type_id
    }
}

impl Eq for AssetType {}

impl std::borrow::Borrow<TypeId> for AssetType {
    #[inline]
    fn borrow(&self) -> &TypeId {
        &self.0.type_id
    }
}

impl PartialEq<TypeId> for AssetType {
    fn eq(&self, other: &TypeId) -> bool {
        self.0.type_id.eq(other)
    }
}

impl PartialEq<AssetType> for TypeId {
    fn eq(&self, other: &AssetType) -> bool {
        other.0.type_id.eq(self)
    }
}

impl fmt::Debug for AssetType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("AssetType")
            .field("type_id", &self.0.type_id)
            .finish()
    }
}

/// The key used to identify assets
#[cfg(feature = "hot-reloading")]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct AssetKey {
    pub type_id: TypeId,
    pub id: SharedString,
    pub cache: WeakAssetCache,
}

#[cfg(feature = "hot-reloading")]
impl AssetKey {
    #[inline]
    pub fn new(id: SharedString, type_id: TypeId, cache: WeakAssetCache) -> Self {
        Self { id, type_id, cache }
    }
}
