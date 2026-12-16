use super::Slicer;
use crate::app_state::AppState;
use crate::service_error::ServiceError;
use crate::slicer_service::open_custom_slicer;
use std::path::PathBuf;
use std::process::Command;

impl Slicer {
    pub fn is_installed(&self) -> bool {
        if let Slicer::Custom = self {
            return true;
        }

        self.flatpak_installed()
    }

    fn flatpak_installed(&self) -> bool {
        let package = get_flatpak_slicer_package(self);
        !package.is_empty()
            && Command::new("flatpak")
                .args(["info", package])
                .output()
                .is_ok_and(|output| output.status.success())
    }

    pub async fn open(
        &self,
        paths: Vec<PathBuf>,
        app_state: &AppState,
    ) -> Result<(), ServiceError> {
        if let Slicer::Custom = self {
            return open_custom_slicer(paths, app_state).await;
        }

        println!("Opening in slicer: {:?}", paths);

        if paths.is_empty() {
            return Err(ServiceError::InternalError(String::from(
                "No models to open",
            )));
        }

        if !self.flatpak_installed() {
            return Err(ServiceError::InternalError(String::from(
                "Slicer not installed",
            )));
        }

        let _ = Command::new("flatpak")
            .arg("run")
            .arg("--file-forwarding")
            .arg(get_flatpak_slicer_package(self))
            .arg("@@")
            .args(paths)
            .arg("@@")
            .spawn()?;

        Ok(())
    }
}

fn get_flatpak_slicer_package(slicer: &Slicer) -> &'static str {
    match slicer {
        Slicer::PrusaSlicer => "com.prusa3d.PrusaSlicer",
        Slicer::OrcaSlicer => "com.orcaslicer.OrcaSlicer",
        Slicer::SnapmakerOrca => "io.github.Snapmaker.Snapmaker_Orca",
        Slicer::Cura => "com.ultimaker.cura",
        Slicer::BambuStudio => "com.bambulab.BambuStudio",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapmaker_selection_round_trips_to_its_own_flatpak() {
        let selection = serde_json::to_string(&Slicer::SnapmakerOrca).unwrap();
        assert_eq!(selection, r#""SnapmakerOrca""#);
        let slicer: Slicer = serde_json::from_str(&selection).unwrap();
        assert_eq!(
            get_flatpak_slicer_package(&slicer),
            "io.github.Snapmaker.Snapmaker_Orca"
        );
        assert_eq!(
            get_flatpak_slicer_package(&Slicer::OrcaSlicer),
            "com.orcaslicer.OrcaSlicer"
        );
    }
}
