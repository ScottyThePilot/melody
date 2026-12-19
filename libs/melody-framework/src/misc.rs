use educe::Educe;
use serenity::client::{Client, Context, FullEvent};
use serenity::framework::Framework;
use tokio::sync::{RwLock, OwnedRwLockReadGuard, OwnedRwLockWriteGuard};

use std::sync::{Arc, Weak};
use std::ops::{Deref, DerefMut};



#[repr(transparent)]
#[derive(Educe)]
#[educe(Debug, Clone(bound = false))]
pub struct FrameworkRef<F> {
  ptr: Arc<RwLock<F>>
}

impl<F> FrameworkRef<F> {
  pub fn new(framework: F) -> Self {
    FrameworkRef { ptr: Arc::new(RwLock::new(framework)) }
  }

  pub fn downgrade(&self) -> FrameworkRefWeak<F> {
    FrameworkRefWeak { ptr: Arc::downgrade(&self.ptr) }
  }

  pub async fn read(self) -> FrameworkRefReadGuard<F> {
    FrameworkRefReadGuard { guard: self.ptr.read_owned().await }
  }

  pub async fn write(self) -> FrameworkRefWriteGuard<F> {
    FrameworkRefWriteGuard { guard: self.ptr.write_owned().await }
  }
}

#[serenity::async_trait]
impl<F> Framework for FrameworkRef<F> where F: Framework {
  async fn init(&mut self, client: &Client) {
    self.ptr.write().await.init(client).await;
  }

  async fn dispatch(&self, ctx: Context, event: FullEvent) {
    self.ptr.read().await.dispatch(ctx, event).await;
  }
}

#[repr(transparent)]
#[derive(Educe)]
#[educe(Debug)]
pub struct FrameworkRefReadGuard<F> {
  guard: OwnedRwLockReadGuard<F>
}

impl<F> Deref for FrameworkRefReadGuard<F> {
  type Target = F;

  fn deref(&self) -> &Self::Target {
    &self.guard
  }
}

#[repr(transparent)]
#[derive(Educe)]
#[educe(Debug)]
pub struct FrameworkRefWriteGuard<F> {
  guard: OwnedRwLockWriteGuard<F>
}

impl<F> Deref for FrameworkRefWriteGuard<F> {
  type Target = F;

  fn deref(&self) -> &Self::Target {
    &self.guard
  }
}

impl<F> DerefMut for FrameworkRefWriteGuard<F> {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.guard
  }
}

#[repr(transparent)]
#[derive(Educe)]
#[educe(Debug(bound = false), Clone(bound = false))]
pub struct FrameworkRefWeak<F> {
  ptr: Weak<RwLock<F>>
}

impl<F> FrameworkRefWeak<F> {
  pub fn upgrade(&self) -> Option<FrameworkRef<F>> {
    self.ptr.upgrade().map(|ptr| FrameworkRef { ptr })
  }
}
