pub mod comic_file;
pub mod movie_catalog;
pub mod omdb;
pub mod superhero_api;

pub use comic_file::FileComicSource;
pub use movie_catalog::FileMovieCatalog;
pub use omdb::{OmdbClient, OmdbSettings};
pub use superhero_api::SuperheroApiClientImpl;
