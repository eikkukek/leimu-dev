use tuhka::vk;

use crate::*;

use sync::{Arc, Mutex, MutexGuard};

struct Inner {
    device: Device,
    tag: Option<CompactStr>,
    handle: Mutex<vk::PipelineCache>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        let handle = *self.handle.get_mut();
        self.device.use_allocation_callbacks(|cb| unsafe {
            self.device.functions()
                .destroy_pipeline_cache(handle, cb);
        });
        if let Some(tag) = &self.tag {
            log::trace!("destroyed `PipelineCache` `{tag}`")
        }
    }
}

/// A pipeline cache object, which **can** be used when creating pipelines.
///
/// To create a pipeline cache use [`Device::create_pipeline_cache`].
#[derive(Clone)]
pub struct PipelineCache {
    inner: Arc<Inner>,
}

/// Specifies parameters for [`PipelineCache`] creation.
///
/// This **can** be used to create a [`PipelineCache`] object with [`Device::create_pipeline_cache`].
pub struct PipelineCacheAttributes<'a> {
    /// An optional debug of the cache.
    pub tag: Option<&'a str>,
    /// Initial, previously acquired data of the cache.
    ///
    /// # Safety
    /// - If this is `Some`:
    ///     - this **must** have been the result of a previous call to [`PipelineCache::get_data`].
    pub initial_data: Option<&'a [u8]>,
}

impl PipelineCache {

    pub(crate) unsafe fn new(
        device: Device,
        attributes: PipelineCacheAttributes<'_>,
    ) -> Result<Self, Error> {
        let create_info = vk::PipelineCacheCreateInfo::default()
            .flags(vk::PipelineCacheCreateFlags::EXTERNALLY_SYNCHRONIZED)
            .initial_data(attributes.initial_data.unwrap_or_default());
        let handle = device.use_allocation_callbacks(|cb| unsafe {
            device.functions().create_pipeline_cache(&create_info, cb)
        }).describe_err("failed to create `VkPipelineCache`")?;
        if let Some(tag) = attributes.tag {
            log::trace!("created `PipelineCache` `{tag}`");
        }
        Ok(Self { inner: Inner {
            device,
            tag: attributes.tag.map(Into::into),
            handle: Mutex::new(handle)
        }.arced()})
    }

    #[inline]
    pub(crate) fn handle(&self) -> MutexGuard<'_, vk::PipelineCache> {
        self.inner.handle.lock()
    }

    /// Gets the current cache data of this cache.
    ///
    /// The returned bytes **can** be used to create another pipeline cache later.
    #[inline]
    pub fn get_data(&self) -> Result<Box<[u8]>, Error> {
        let handle = self.inner.handle.lock();
        unsafe  {
            let len = self.inner.device
                .functions()
                .get_pipeline_cache_data_len(*handle)
                .describe_err("`vkGetPipelineCacheData` failed")?
                .0;
            let mut data = Box::new_uninit_slice(len).assume_init();
            self.inner.device
                .functions()
                .get_pipeline_cache_data(*handle, &mut data)
                .unwrap();
            Ok(data)
        }
    }
}
