use crate::Tab;
use sketchcraft_doc::{Id, Page};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineTarget {
    pub tab: usize,
    pub page_id: Id,
    pub layer_id: Id,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Access {
    Editable,
    Hidden,
    Locked,
    Missing,
}

impl LineTarget {
    pub fn active(index: usize, tab: &Tab) -> Option<Self> {
        Some(Self {
            tab: index,
            page_id: tab.project.pages.get(tab.page)?.id,
            layer_id: tab.active_layer()?,
        })
    }

    pub fn access(self, page: &Page) -> Access {
        if page.id != self.page_id {
            return Access::Missing;
        }
        match page
            .layers()
            .into_iter()
            .find(|v| v.layer.id == self.layer_id)
        {
            Some(v) if v.locked => Access::Locked,
            Some(v) if v.visible => Access::Editable,
            Some(_) => Access::Hidden,
            None => Access::Missing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchcraft_doc::{Group, LayerNode, Project};

    #[test]
    fn target_uses_tab_page_and_effective_layer_access() {
        let mut tab = Tab::new(Project::new("Test"));
        let target = LineTarget::active(2, &tab).unwrap();
        assert_eq!(target.tab, 2);
        assert_ne!(Some(target), LineTarget::active(3, &tab));
        let page = &mut tab.project.pages[0];
        assert_eq!(target.access(page), Access::Editable);
        page.layers = vec![LayerNode::Group(Group {
            id: tab.project.ids.fresh(),
            name: "Group".into(),
            visible: false,
            locked: true,
            children: std::mem::take(&mut page.layers),
        })];
        assert_eq!(target.access(page), Access::Locked);
        let LayerNode::Group(group) = &mut page.layers[0] else {
            panic!()
        };
        group.locked = false;
        assert_eq!(target.access(page), Access::Hidden);
        assert_eq!(
            LineTarget {
                page_id: Id(0),
                ..target
            }
            .access(page),
            Access::Missing
        );
        assert_eq!(
            LineTarget {
                layer_id: Id(0),
                ..target
            }
            .access(page),
            Access::Missing
        );
    }
}
